# Записи 1820001–1821000

[По модулям](README.md) · [Предыдущий том](symbols-1820.md) · [Следующий том](symbols-1822.md)

<a id="sym-1820001"></a>

## gamesdk::Trace::endAsyncSection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 132 · function

```
void gamesdk::Trace::endAsyncSection(const char * name,int64_t value)
```

AST · строки 132–138

```
133 Если (!ATrace_endAsyncSection || !isEnabled())
134   Завершает вызов без значения
137 Вызывает ATrace_endAsyncSection(name, value)
```

<a id="sym-1820002"></a>

## gamesdk::Trace::setCounter

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 140 · function

```
void gamesdk::Trace::setCounter(const char * name,int64_t value)
```

AST · строки 140–146

```
141 Если (!ATrace_setCounter || !isEnabled())
142   Завершает вызов без значения
145 Вызывает ATrace_setCounter(name, value)
```

<a id="sym-1820003"></a>

## gamesdk::Trace::supportsBasicATrace

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 148 · function

```
bool gamesdk::Trace::supportsBasicATrace() const
```

AST · строки 148–150

```
149 Возвращает ATrace_beginSection && ATrace_endSection
```

<a id="sym-1820004"></a>

## gamesdk::Trace::supportsFullATrace

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 152 · function

```
bool gamesdk::Trace::supportsFullATrace() const
```

AST · строки 152–155

```
153 Возвращает supportsBasicATrace() && ATrace_beginAsyncSection && ATrace_endAsyncSection && ATrace_setCounter
```

<a id="sym-1820005"></a>

## gamesdk::Trace::getInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 157 · function

```
Trace * gamesdk::Trace::getInstance()
```

AST · строки 157–160

```
158 Объявляет — static std::unique_ptr<Trace> trace = Trace::create();
159 Возвращает trace.get()
```

<a id="sym-1820006"></a>

## gamesdk::ScopedTrace::ScopedTrace

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 173 · function

```
gamesdk::ScopedTrace::ScopedTrace(const char * name)
```

AST · строки 173–181

```
174 Объявляет — Trace *trace = Trace::getInstance();
175 Если (!trace->isAvailable() || !trace->isEnabled())
176   Завершает вызов без значения
179 Вызывает trace->beginSection(name)
180 Записывает в mIsTracing значение true
```

<a id="sym-1820007"></a>

## gamesdk::ScopedTrace::~ScopedTrace

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 183 · function

```
gamesdk::ScopedTrace::~ScopedTrace()
```

AST · строки 183–190

```
184 Если (!mIsTracing)
185   Завершает вызов без значения
188 Объявляет — Trace *trace = Trace::getInstance();
189 Вызывает trace->endSection()
```

<a id="sym-1820008"></a>

## apk_utils::NativeAsset::NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.cpp, строка 28 · function

```
apk_utils::NativeAsset::NativeAsset(const char * name)
```

AST · строки 28–36

```
29 Объявляет — auto java_asset_manager = gamesdk::jni::AppContext().getAssets();
30 Объявляет — AAssetManager* mgr = AAssetManager_fromJava( gamesdk::jni::Env(), (jobject)java_asset_manager.obj_);
32 Записывает в asset значение AAssetManager_open(mgr, name, AASSET_MODE_BUFFER)
33 Если (asset == nullptr)
34   Вызывает ALOGW("Can't find %s in APK", name)
```

<a id="sym-1820009"></a>

## apk_utils::NativeAsset::NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.cpp, строка 37 · function

```
apk_utils::NativeAsset::NativeAsset(NativeAsset && a)
```

AST · строки 37–39

```
37 Инициализирует — : asset(a.asset)
38 Записывает в a.asset значение nullptr
```

<a id="sym-1820010"></a>

## apk_utils::NativeAsset::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.cpp, строка 40 · function

```
NativeAsset & apk_utils::NativeAsset::operator =(NativeAsset && a)
```

Границы Ctags · строки 40–44

```
41 Записывает в asset значение a.asset
42 Записывает в a.asset значение nullptr
43 Возвращает *this
```

<a id="sym-1820011"></a>

## apk_utils::NativeAsset::~NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.cpp, строка 45 · function

```
apk_utils::NativeAsset::~NativeAsset()
```

AST · строки 45–49

```
46 Если (asset != nullptr)
47   Вызывает AAsset_close(asset)
```

<a id="sym-1820012"></a>

## apk_utils::NativeAsset::IsValid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.cpp, строка 50 · function

```
bool apk_utils::NativeAsset::IsValid()
```

Результат определяет оператор != для левого операнда asset и правого операнда nullptr.

AST · строки 50–50

```
50 Возвращает asset != nullptr
```

<a id="sym-1820013"></a>

## apk_utils::NativeAsset::operator AAsset*

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.cpp, строка 51 · function

```
apk_utils::NativeAsset::operator AAsset*()
```

Границы Ctags · строки 51–51

```
51 Возвращает asset
```

<a id="sym-1820014"></a>

## apk_utils::NativeAsset::NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 31 · prototype

```
apk_utils::NativeAsset::NativeAsset(const char * name)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820008)

<a id="sym-1820015"></a>

## apk_utils::NativeAsset::NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 32 · prototype

```
apk_utils::NativeAsset::NativeAsset(NativeAsset && a)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820009)

<a id="sym-1820016"></a>

## apk_utils::NativeAsset::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 33 · prototype

```
NativeAsset & apk_utils::NativeAsset::operator =(NativeAsset && a)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820010)

<a id="sym-1820017"></a>

## apk_utils::NativeAsset::NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 35 · prototype

```
apk_utils::NativeAsset::NativeAsset(const NativeAsset & a)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1820018"></a>

## apk_utils::NativeAsset::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 36 · prototype

```
NativeAsset & apk_utils::NativeAsset::operator =(const NativeAsset & a)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1820019"></a>

## apk_utils::NativeAsset::~NativeAsset

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 38 · prototype

```
apk_utils::NativeAsset::~NativeAsset()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820011)

<a id="sym-1820020"></a>

## apk_utils::NativeAsset::IsValid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 39 · prototype

```
bool apk_utils::NativeAsset::IsValid()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820012)

<a id="sym-1820021"></a>

## apk_utils::NativeAsset::operator AAsset*

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/apk_utils.h, строка 40 · prototype

```
apk_utils::NativeAsset::operator AAsset*()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820013)

<a id="sym-1820022"></a>

## gamesdk::jni::InitActivityClassLoader

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 28 · function

```
void gamesdk::jni::InitActivityClassLoader()
```

AST · строки 28–44

```
29 Если (activity_class_loader_.IsNull())
30   Объявляет — jobject activity = AppContextGlobalRef();
31   Объявляет — jclass activity_clazz = Env()->GetObjectClass(activity);
32   Объявляет — jmethodID get_class_loader = Env()->GetMethodID( activity_clazz, "getClassLoader", "()Ljava/lang/ClassLoader;");
34   Записывает в activity_class_loader_ значение Env()->CallObjectMethod(activity, get_class_loader)
37   Объявляет — jclass class_loader = Env()->FindClass("java/lang/ClassLoader");
39   Записывает в find_class_ значение Env()->GetMethodID( class_loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;")
41   Вызывает Env()->DeleteLocalRef(activity_clazz)
42   Вызывает Env()->DeleteLocalRef(class_loader)
```

<a id="sym-1820023"></a>

## gamesdk::jni::Init

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 46 · function

```
void gamesdk::jni::Init(JNIEnv * env,jobject ctx)
```

Передаёт управление Ctx::Init с аргументами env, ctx. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает Ctx::Init(env, ctx)
```

<a id="sym-1820024"></a>

## gamesdk::jni::Destroy

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 47 · function

```
void gamesdk::jni::Destroy()
```

Передаёт управление Ctx::Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает Ctx::Destroy()
```

<a id="sym-1820025"></a>

## gamesdk::jni::IsValid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 48 · function

```
bool gamesdk::jni::IsValid()
```

AST · строки 48–50

```
49 Возвращает Ctx::Instance() != nullptr && Ctx::Instance()->IsValid()
```

<a id="sym-1820026"></a>

## gamesdk::jni::Env

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 51 · function

```
JNIEnv * gamesdk::jni::Env()
```

AST · строки 51–51

```
51 Возвращает Ctx::Instance()->Env()
```

<a id="sym-1820027"></a>

## gamesdk::jni::DetachThread

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 52 · function

```
void gamesdk::jni::DetachThread()
```

AST · строки 52–52

```
52 Возвращает Ctx::Instance()->DetachThread()
```

<a id="sym-1820028"></a>

## gamesdk::jni::AppContextGlobalRef

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 53 · function

```
jobject gamesdk::jni::AppContextGlobalRef()
```

AST · строки 53–53

```
53 Возвращает Ctx::Instance()->AppCtx()
```

<a id="sym-1820029"></a>

## gamesdk::jni::FindClass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 55 · function

```
jclass gamesdk::jni::FindClass(const char * class_name)
```

AST · строки 55–68

```
56 Объявляет — jclass jni_class = Env()->FindClass(class_name);
58 Если (jni_class == NULL)
59   Вызывает InitActivityClassLoader()
61   Вызывает Env()->ExceptionClear()
62   Объявляет — jstring class_jname = Env()->NewStringUTF(class_name);
63   Записывает в jni_class значение (jclass)(Env()->CallObjectMethod(activity_class_loader_, find_class_, class_jname))
65   Вызывает Env()->DeleteLocalRef(class_jname)
67 Возвращает jni_class
```

<a id="sym-1820030"></a>

## gamesdk::jni::NewObjectV

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 70 · function

```
LocalObject gamesdk::jni::NewObjectV(const char * cclz,const char * ctorSig,va_list argptr)
```

AST · строки 70–75

```
71 Объявляет — jclass clz = FindClass(cclz);
72 Объявляет — jmethodID constructor = Env()->GetMethodID(clz, "<init>", ctorSig);
73 Объявляет — jobject o = Env()->NewObjectV(clz, constructor, argptr);
74 Возвращает LocalObject(o, clz)
```

<a id="sym-1820031"></a>

## gamesdk::jni::NewObject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 76 · function

```
LocalObject gamesdk::jni::NewObject(const char * cclz,const char * ctorSig,...)
```

AST · строки 76–82

```
77 Объявляет — va_list argptr;
78 Вызывает va_start(argptr, ctorSig)
79 Объявляет — auto o = NewObjectV(cclz, ctorSig, argptr);
80 Вызывает va_end(argptr)
81 Возвращает o
```

<a id="sym-1820032"></a>

## gamesdk::jni::LocalObject::CallObjectMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 83 · function

```
jobject gamesdk::jni::LocalObject::CallObjectMethod(const char * name,const char * sig,...) const
```

AST · строки 83–91

```
85 Объявляет — jmethodID mid = Env()->GetMethodID(clz_, name, sig);
86 Объявляет — va_list argptr;
87 Вызывает va_start(argptr, sig)
88 Объявляет — jobject o = Env()->CallObjectMethodV(obj_, mid, argptr);
89 Вызывает va_end(argptr)
90 Возвращает o
```

<a id="sym-1820033"></a>

## gamesdk::jni::LocalObject::CallStaticObjectMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 92 · function

```
jobject gamesdk::jni::LocalObject::CallStaticObjectMethod(const char * name,const char * sig,...) const
```

AST · строки 92–100

```
94 Объявляет — jmethodID mid = Env()->GetStaticMethodID(clz_, name, sig);
95 Объявляет — va_list argptr;
96 Вызывает va_start(argptr, sig)
97 Объявляет — jobject o = Env()->CallStaticObjectMethodV(clz_, mid, argptr);
98 Вызывает va_end(argptr)
99 Возвращает o
```

<a id="sym-1820034"></a>

## gamesdk::jni::LocalObject::CallStringMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 101 · function

```
String gamesdk::jni::LocalObject::CallStringMethod(const char * name,const char * sig,...) const
```

AST · строки 101–110

```
103 Объявляет — jmethodID mid = Env()->GetMethodID(clz_, name, sig);
104 Объявляет — va_list argptr;
105 Вызывает va_start(argptr, sig)
106 Объявляет — jobject o = Env()->CallObjectMethodV(obj_, mid, argptr);
107 Вызывает va_end(argptr)
108 Объявляет — String s((jstring)o);
109 Возвращает s
```

<a id="sym-1820035"></a>

## gamesdk::jni::LocalObject::CallVoidMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 111 · function

```
void gamesdk::jni::LocalObject::CallVoidMethod(const char * name,const char * sig,...) const
```

AST · строки 111–117

```
112 Объявляет — jmethodID mid = Env()->GetMethodID(clz_, name, sig);
113 Объявляет — va_list argptr;
114 Вызывает va_start(argptr, sig)
115 Вызывает Env()->CallVoidMethodV(obj_, mid, argptr)
116 Вызывает va_end(argptr)
```

<a id="sym-1820036"></a>

## gamesdk::jni::LocalObject::CallIntMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 118 · function

```
int gamesdk::jni::LocalObject::CallIntMethod(const char * name,const char * sig,...) const
```

AST · строки 118–125

```
119 Объявляет — jmethodID mid = Env()->GetMethodID(clz_, name, sig);
120 Объявляет — va_list argptr;
121 Вызывает va_start(argptr, sig)
122 Объявляет — int r = Env()->CallIntMethodV(obj_, mid, argptr);
123 Вызывает va_end(argptr)
124 Возвращает r
```

<a id="sym-1820037"></a>

## gamesdk::jni::LocalObject::CallBooleanMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 126 · function

```
bool gamesdk::jni::LocalObject::CallBooleanMethod(const char * name,const char * sig,...) const
```

AST · строки 126–134

```
128 Объявляет — jmethodID mid = Env()->GetMethodID(clz_, name, sig);
129 Объявляет — va_list argptr;
130 Вызывает va_start(argptr, sig)
131 Объявляет — bool r = Env()->CallBooleanMethodV(obj_, mid, argptr);
132 Вызывает va_end(argptr)
133 Возвращает r
```

<a id="sym-1820038"></a>

## gamesdk::jni::GetExceptionMessage

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 135 · function

```
std::string gamesdk::jni::GetExceptionMessage()
```

AST · строки 135–150

```
136 Объявляет — std::string msg;
137 Объявляет — jthrowable exception = Env()->ExceptionOccurred();
138 Вызывает Env()->ExceptionClear()
139 Объявляет — jclass oclass = FindClass("java/lang/Object");
140 Объявляет — jmethodID toString = Env()->GetMethodID(oclass, "toString", "()Ljava/lang/String;");
142 Объявляет — jstring s = (jstring)Env()->CallObjectMethod(exception, toString);
143 Объявляет — const char* utf = Env()->GetStringUTFChars(s, nullptr);
144 Записывает в msg значение utf
145 Вызывает Env()->ReleaseStringUTFChars(s, utf)
146 Вызывает Env()->DeleteLocalRef(oclass)
147 Вызывает Env()->DeleteLocalRef(s)
148 Вызывает Env()->DeleteLocalRef(exception)
149 Возвращает msg
```

<a id="sym-1820039"></a>

## gamesdk::jni::RemoveSensitiveInfoFromExceptionMessage

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 151 · function

```
std::string gamesdk::jni::RemoveSensitiveInfoFromExceptionMessage(const std::string & exception_message)
```

AST · строки 151–159

```
153 Объявляет — std::string exception_prefix = "Exception:";
154 Объявляет — std::size_t found = exception_message.find(exception_prefix);
155 Если (found != std::string::npos)
156   Возвращает exception_message.substr(0, found + exception_prefix.length())
158 Возвращает exception_message
```

<a id="sym-1820040"></a>

## gamesdk::jni::CheckForException

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 160 · function

```
bool gamesdk::jni::CheckForException(std::string & msg)
```

AST · строки 160–166

```
161 Если (Env()->ExceptionCheck())
162   Записывает в msg значение GetExceptionMessage()
163   Возвращает true
165 Возвращает false
```

<a id="sym-1820041"></a>

## gamesdk::jni::LocalObject::GetObjectField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 167 · function

```
LocalObject gamesdk::jni::LocalObject::GetObjectField(const char * field_name,const char * sig) const
```

AST · строки 167–176

```
169 Объявляет — jfieldID fid = Env()->GetFieldID(clz_, field_name, sig);
170 Если (!RawExceptionCheck())
171   Объявляет — auto out = Env()->GetObjectField(obj_, fid);
172   Возвращает LocalObject(out, nullptr)
173 Иначе
174   Возвращает LocalObject(nullptr, nullptr)
```

<a id="sym-1820042"></a>

## gamesdk::jni::LocalObject::GetIntField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 177 · function

```
int gamesdk::jni::LocalObject::GetIntField(const char * field_name) const
```

AST · строки 177–183

```
178 Объявляет — jfieldID fid = Env()->GetFieldID(clz_, field_name, "I");
179 Если (!RawExceptionCheck())
180   Возвращает Env()->GetIntField(obj_, fid)
181 Иначе
182   Возвращает BAD_FIELD
```

<a id="sym-1820043"></a>

## gamesdk::jni::LocalObject::GetBooleanField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 184 · function

```
bool gamesdk::jni::LocalObject::GetBooleanField(const char * field_name) const
```

AST · строки 184–190

```
185 Объявляет — jfieldID fid = Env()->GetFieldID(clz_, field_name, "Z");
186 Если (!RawExceptionCheck())
187   Возвращает Env()->GetBooleanField(obj_, fid)
188 Иначе
189   Возвращает false
```

<a id="sym-1820044"></a>

## gamesdk::jni::LocalObject::GetLongField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 191 · function

```
int64_t gamesdk::jni::LocalObject::GetLongField(const char * field_name) const
```

AST · строки 191–197

```
192 Объявляет — jfieldID fid = Env()->GetFieldID(clz_, field_name, "J");
193 Если (!RawExceptionCheck())
194   Возвращает Env()->GetLongField(obj_, fid)
195 Иначе
196   Возвращает BAD_FIELD
```

<a id="sym-1820045"></a>

## gamesdk::jni::GetByteArrayBytesAndDeleteRef

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 198 · function

```
std::vector<unsigned char> gamesdk::jni::GetByteArrayBytesAndDeleteRef(jbyteArray jbs)
```

AST · строки 198–204

```
199 Объявляет — jbyte* bs = Env()->GetByteArrayElements(jbs, 0);
200 Объявляет — std::vector<unsigned char> ret(bs, bs + Env()->GetArrayLength(jbs));
201 Вызывает Env()->ReleaseByteArrayElements(jbs, bs, JNI_ABORT)
202 Вызывает Env()->DeleteLocalRef(jbs)
203 Возвращает ret
```

<a id="sym-1820046"></a>

## gamesdk::jni::GetStaticStringField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 206 · function

```
jni::String gamesdk::jni::GetStaticStringField(const char * class_name,const char * field_name)
```

AST · строки 206–214

```
208 Объявляет — JNIEnv* env = Env();
209 Объявляет — LocalObject obj;
210 Вызывает obj.Cast(class_name)
211 Объявляет — jclass clz = obj;
212 Объявляет — jfieldID fid = env->GetStaticFieldID(clz, field_name, "Ljava/lang/String;");
213 Возвращает (jstring)env->GetStaticObjectField(clz, fid)
```

<a id="sym-1820047"></a>

## gamesdk::jni::DumpLocalRefTable

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.cpp, строка 217 · function

```
void gamesdk::jni::DumpLocalRefTable()
```

AST · строки 217–224

```
218 Объявляет — JNIEnv* env = Env();
219 Объявляет — jclass vm_class = env->FindClass("dalvik/system/VMDebug");
220 Объявляет — jmethodID dump_mid = env->GetStaticMethodID(vm_class, "dumpReferenceTables", "()V");
222 Вызывает env->CallStaticVoidMethod(vm_class, dump_mid)
223 Вызывает env->DeleteLocalRef(vm_class)
```

<a id="sym-1820048"></a>

## gamesdk::jni::Init

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 46 · prototype

```
void gamesdk::jni::Init(JNIEnv * env,jobject ctx)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820023)

Комментарий исходника

```
Management of jni envs and the app context.
```

<a id="sym-1820049"></a>

## gamesdk::jni::Destroy

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 47 · prototype

```
void gamesdk::jni::Destroy()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820024)

<a id="sym-1820050"></a>

## gamesdk::jni::IsValid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 48 · prototype

```
bool gamesdk::jni::IsValid()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820025)

<a id="sym-1820051"></a>

## gamesdk::jni::Env

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 49 · prototype

```
JNIEnv * gamesdk::jni::Env()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820026)

<a id="sym-1820052"></a>

## gamesdk::jni::DetachThread

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 50 · prototype

```
void gamesdk::jni::DetachThread()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820027)

<a id="sym-1820053"></a>

## gamesdk::jni::AppContextGlobalRef

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 51 · prototype

```
jobject gamesdk::jni::AppContextGlobalRef()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820028)

<a id="sym-1820054"></a>

## gamesdk::jni::FindClass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 54 · prototype

```
jclass gamesdk::jni::FindClass(const char * class_name)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820029)

Комментарий исходника

```
It is the responsibility of the caller to delete the returned local
reference.
```

<a id="sym-1820055"></a>

## gamesdk::jni::String::String

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 64 · function

```
gamesdk::jni::String::String(const char * s)
```

AST · строки 64–64

```
64 Инициализирует — : j_str_(Env()->NewStringUTF(s)), c_str_(nullptr)
64 Пустое тело функции.
```

<a id="sym-1820056"></a>

## gamesdk::jni::String::String

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 65 · function

```
gamesdk::jni::String::String(jstring s)
```

AST · строки 65–65

```
65 Инициализирует — : j_str_(s), c_str_(nullptr)
65 Пустое тело функции.
```

<a id="sym-1820057"></a>

## gamesdk::jni::String::String

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 66 · function

```
gamesdk::jni::String::String(String && rhs)
```

AST · строки 66–69

```
66 Инициализирует — : j_str_(rhs.j_str_), c_str_(rhs.c_str_)
67 Записывает в rhs.j_str_ значение nullptr
68 Записывает в rhs.c_str_ значение nullptr
```

<a id="sym-1820058"></a>

## gamesdk::jni::String::String

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 70 · function

```
gamesdk::jni::String::String(const String & rhs)
```

AST · строки 70–74

```
70 Инициализирует — : j_str_(rhs.j_str_), c_str_(nullptr)
71 Если (j_str_ != nullptr)
72   Записывает в j_str_ значение reinterpret_cast<jstring>(Env()->NewLocalRef(j_str_))
```

<a id="sym-1820059"></a>

## gamesdk::jni::String::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 75 · function

```
String & gamesdk::jni::String::operator =(const String & rhs)
```

Границы Ctags · строки 75–84

```
76 Если (this != &rhs)
77   Вызывает Release()
78   Если (rhs.j_str_ != nullptr)
79     Записывает в j_str_ значение reinterpret_cast<jstring>(Env()->NewLocalRef(rhs.j_str_))
83 Возвращает *this
```

<a id="sym-1820060"></a>

## gamesdk::jni::String::J

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 85 · function

```
jstring gamesdk::jni::String::J() const
```

AST · строки 85–85

```
85 Возвращает j_str_
```

<a id="sym-1820061"></a>

## gamesdk::jni::String::C

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 86 · function

```
const char * gamesdk::jni::String::C()
```

AST · строки 86–91

```
87 Если (c_str_ == nullptr && j_str_ != nullptr)
88   Записывает в c_str_ значение Env()->GetStringUTFChars(j_str_, nullptr)
90 Возвращает c_str_
```

<a id="sym-1820062"></a>

## gamesdk::jni::String::~String

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 92 · function

```
gamesdk::jni::String::~String()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает Release()
```

<a id="sym-1820063"></a>

## gamesdk::jni::String::Release

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 93 · function

```
void gamesdk::jni::String::Release()
```

AST · строки 93–102

```
94 Если (c_str_ != nullptr)
95   Вызывает Env()->ReleaseStringUTFChars(j_str_, c_str_)
96   Записывает в c_str_ значение nullptr
98 Если (j_str_ != nullptr)
99   Вызывает Env()->DeleteLocalRef(j_str_)
100   Записывает в j_str_ значение nullptr
```

<a id="sym-1820064"></a>

## gamesdk::jni::LocalObject::LocalObject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 118 · function

```
gamesdk::jni::LocalObject::LocalObject(jobject o=nullptr,jclass c=nullptr)
```

AST · строки 118–118

```
118 Инициализирует — : obj_(o), clz_(c)
118 Пустое тело функции.
```

<a id="sym-1820065"></a>

## gamesdk::jni::LocalObject::~LocalObject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 119 · function

```
gamesdk::jni::LocalObject::~LocalObject()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает Release()
```

<a id="sym-1820066"></a>

## gamesdk::jni::LocalObject::LocalObject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 120 · function

```
gamesdk::jni::LocalObject::LocalObject(LocalObject && o)
```

AST · строки 120–123

```
120 Инициализирует — : obj_(o.obj_), clz_(o.clz_)
121 Записывает в o.obj_ значение nullptr
122 Записывает в o.clz_ значение nullptr
```

<a id="sym-1820067"></a>

## gamesdk::jni::LocalObject::LocalObject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 124 · prototype

```
gamesdk::jni::LocalObject::LocalObject(const LocalObject & o)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1820068"></a>

## gamesdk::jni::LocalObject::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 125 · prototype

```
LocalObject & gamesdk::jni::LocalObject::operator =(const LocalObject & o)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1820069"></a>

## gamesdk::jni::LocalObject::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 126 · function

```
LocalObject & gamesdk::jni::LocalObject::operator =(LocalObject && o)
```

Границы Ctags · строки 126–142

```
127 Если (obj_ != o.obj_)
128   Если (obj_ != nullptr)
129     Вызывает Env()->DeleteLocalRef(obj_)
131   Записывает в obj_ значение o.obj_
133 Если (clz_ != o.clz_)
134   Если (clz_ != nullptr)
135     Вызывает Env()->DeleteLocalRef(clz_)
137   Записывает в clz_ значение o.clz_
139 Записывает в o.obj_ значение nullptr
140 Записывает в o.clz_ значение nullptr
141 Возвращает *this
```

<a id="sym-1820070"></a>

## gamesdk::jni::LocalObject::ObjNewRef

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 143 · function

```
jobject gamesdk::jni::LocalObject::ObjNewRef() const
```

AST · строки 143–146

```
144 Если (obj_ != nullptr)
144   Возвращает Env()->NewLocalRef(obj_)
145 Возвращает obj_
```

<a id="sym-1820071"></a>

## gamesdk::jni::LocalObject::ClassNewRef

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 147 · function

```
jclass gamesdk::jni::LocalObject::ClassNewRef() const
```

AST · строки 147–150

```
148 Если (clz_ != nullptr)
148   Возвращает (jclass)Env()->NewLocalRef(clz_)
149 Возвращает clz_
```

<a id="sym-1820072"></a>

## gamesdk::jni::LocalObject::AsObjectArray

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 151 · function

```
jobjectArray gamesdk::jni::LocalObject::AsObjectArray() const
```

AST · строки 151–153

```
152 Возвращает reinterpret_cast<jobjectArray>(obj_)
```

<a id="sym-1820073"></a>

## gamesdk::jni::LocalObject::IsNull

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 154 · function

```
bool gamesdk::jni::LocalObject::IsNull() const
```

Результат определяет оператор == для левого операнда obj_ и правого операнда nullptr.

AST · строки 154–154

```
154 Возвращает obj_ == nullptr
```

<a id="sym-1820074"></a>

## gamesdk::jni::LocalObject::ClassIsNull

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 155 · function

```
bool gamesdk::jni::LocalObject::ClassIsNull() const
```

Результат определяет оператор == для левого операнда clz_ и правого операнда nullptr.

AST · строки 155–155

```
155 Возвращает clz_ == nullptr
```

<a id="sym-1820075"></a>

## gamesdk::jni::LocalObject::operator jobject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 156 · function

```
gamesdk::jni::LocalObject::operator jobject() const
```

Границы Ctags · строки 156–156

```
156 Возвращает obj_
```

<a id="sym-1820076"></a>

## gamesdk::jni::LocalObject::operator jclass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 157 · function

```
gamesdk::jni::LocalObject::operator jclass() const
```

Границы Ctags · строки 157–157

```
157 Возвращает clz_
```

<a id="sym-1820077"></a>

## gamesdk::jni::LocalObject::SetObj

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 158 · function

```
void gamesdk::jni::LocalObject::SetObj(jobject o)
```

AST · строки 158–161

```
159 Если (obj_ != nullptr)
159   Вызывает Env()->DeleteLocalRef(obj_)
160 Записывает в obj_ значение o
```

<a id="sym-1820078"></a>

## gamesdk::jni::LocalObject::SetClass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 162 · function

```
void gamesdk::jni::LocalObject::SetClass(jclass c)
```

AST · строки 162–165

```
163 Если (clz_ != nullptr)
163   Вызывает Env()->DeleteLocalRef(clz_)
164 Записывает в clz_ значение c
```

<a id="sym-1820079"></a>

## gamesdk::jni::LocalObject::Cast

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 168 · function

```
bool gamesdk::jni::LocalObject::Cast(const std::string & clz_to="")
```

AST · строки 168–181

```
169 Объявляет — jclass c;
170 Если (clz_to.empty())
171   Если (obj_ == nullptr)
172     Записывает в c значение nullptr
173   Иначе
174     Записывает в c значение Env()->GetObjectClass(obj_)
175 Иначе
176   Записывает в c значение FindClass(clz_to.c_str())
178 Если (c == nullptr)
178   Возвращает false
179 Вызывает SetClass(c)
180 Возвращает true
```

<a id="sym-1820080"></a>

## gamesdk::jni::LocalObject::CallObjectMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 188 · prototype

```
jobject gamesdk::jni::LocalObject::CallObjectMethod(const char * name,const char * sig,...) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820032)

Комментарий исходника

```
These methods take a variable number of arguments and have the return the
type indicated. The arguments are passed directly to JNI and it's not
type-safe, so:
All object arguments should be jobjects, NOT LocalObject.
All string arguments should be jstrings, NOT String.
```

<a id="sym-1820081"></a>

## gamesdk::jni::LocalObject::CallStaticObjectMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 189 · prototype

```
jobject gamesdk::jni::LocalObject::CallStaticObjectMethod(const char * name,const char * sig,...) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820033)

<a id="sym-1820082"></a>

## gamesdk::jni::LocalObject::CallStringMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 191 · prototype

```
jni::String gamesdk::jni::LocalObject::CallStringMethod(const char * name,const char * sig,...) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820034)

<a id="sym-1820083"></a>

## gamesdk::jni::LocalObject::CallVoidMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 192 · prototype

```
void gamesdk::jni::LocalObject::CallVoidMethod(const char * name,const char * sig,...) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820035)

<a id="sym-1820084"></a>

## gamesdk::jni::LocalObject::CallIntMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 193 · prototype

```
int gamesdk::jni::LocalObject::CallIntMethod(const char * name,const char * sig,...) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820036)

<a id="sym-1820085"></a>

## gamesdk::jni::LocalObject::CallBooleanMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 194 · prototype

```
bool gamesdk::jni::LocalObject::CallBooleanMethod(const char * name,const char * sig,...) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820037)

<a id="sym-1820086"></a>

## gamesdk::jni::LocalObject::GetObjectField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 198 · prototype

```
LocalObject gamesdk::jni::LocalObject::GetObjectField(const char * field_name,const char * sig) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820041)

Комментарий исходника

```
Returns a null object if the field could not be found (and exception will
be set)
```

<a id="sym-1820087"></a>

## gamesdk::jni::LocalObject::GetIntField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 200 · prototype

```
int gamesdk::jni::LocalObject::GetIntField(const char * field_name) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820042)

Комментарий исходника

```
Returns BAD_FIELD is the field could not be found (and exception is set)
```

<a id="sym-1820088"></a>

## gamesdk::jni::LocalObject::GetBooleanField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 201 · prototype

```
bool gamesdk::jni::LocalObject::GetBooleanField(const char * field_name) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820043)

<a id="sym-1820089"></a>

## gamesdk::jni::LocalObject::GetLongField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 202 · prototype

```
int64_t gamesdk::jni::LocalObject::GetLongField(const char * field_name) const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820044)

<a id="sym-1820090"></a>

## gamesdk::jni::LocalObject::Release

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 205 · function

```
void gamesdk::jni::LocalObject::Release()
```

AST · строки 205–214

```
206 Если (clz_ != nullptr)
207   Вызывает Env()->DeleteLocalRef(clz_)
209 Если (obj_ != nullptr)
210   Вызывает Env()->DeleteLocalRef(obj_)
212 Записывает в obj_ значение nullptr
213 Записывает в clz_ значение nullptr
```

<a id="sym-1820091"></a>

## gamesdk::jni::NewObjectV

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 217 · prototype

```
LocalObject gamesdk::jni::NewObjectV(const char * cclz,const char * ctorSig,va_list argptr)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820030)

<a id="sym-1820092"></a>

## gamesdk::jni::NewObject

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 218 · prototype

```
LocalObject gamesdk::jni::NewObject(const char * cclz,const char * ctorSig,...)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820031)

<a id="sym-1820093"></a>

## gamesdk::jni::RawExceptionCheck

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 220 · function

```
bool gamesdk::jni::RawExceptionCheck()
```

AST · строки 220–220

```
220 Возвращает Env()->ExceptionCheck()
```

<a id="sym-1820094"></a>

## gamesdk::jni::GetExceptionMessage

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 222 · prototype

```
std::string gamesdk::jni::GetExceptionMessage()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820038)

Комментарий исходника

```
This will clear the exception and get the exception message.
```

<a id="sym-1820095"></a>

## gamesdk::jni::RemoveSensitiveInfoFromExceptionMessage

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 223 · prototype

```
std::string gamesdk::jni::RemoveSensitiveInfoFromExceptionMessage(const std::string & exception_message)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820039)

<a id="sym-1820096"></a>

## gamesdk::jni::CheckForException

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 228 · prototype

```
bool gamesdk::jni::CheckForException(std::string & msg)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820040)

Комментарий исходника

```
Do a RawExceptionCheck and return the result of it, filling in the msg with
the
exception message if one was thrown. Also clears the exception.
```

<a id="sym-1820097"></a>

## gamesdk::jni::GetByteArrayBytesAndDeleteRef

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 230 · prototype

```
std::vector<unsigned char> gamesdk::jni::GetByteArrayBytesAndDeleteRef(jbyteArray jbs)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820045)

<a id="sym-1820098"></a>

## gamesdk::jni::GetStaticStringField

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 232 · prototype

```
jni::String gamesdk::jni::GetStaticStringField(const char * class_name,const char * field_name)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820046)

<a id="sym-1820099"></a>

## gamesdk::jni::DumpLocalRefTable

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 237 · prototype

```
void gamesdk::jni::DumpLocalRefTable()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820047)

<a id="sym-1820100"></a>

## gamesdk::jni::DumpLocalRefTable

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_helper.h, строка 239 · function

```
void gamesdk::jni::DumpLocalRefTable()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1820101"></a>

## gamesdk::jni::AppContext

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.cpp, строка 23 · function

```
android::content::Context gamesdk::jni::AppContext()
```

AST · строки 23–25

```
24 Возвращает Env()->NewLocalRef(AppContextGlobalRef())
```

<a id="sym-1820102"></a>

## gamesdk::jni::java::Object::Object

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 32 · function

```
gamesdk::jni::java::Object::Object(const char * className,const char * ctorSig,...)
```

AST · строки 32–37

```
33 Объявляет — va_list argptr;
34 Вызывает va_start(argptr, ctorSig)
35 Записывает в obj_ значение NewObjectV(className, ctorSig, argptr)
36 Вызывает va_end(argptr)
```

<a id="sym-1820103"></a>

## gamesdk::jni::java::Object::Object

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 38 · function

```
gamesdk::jni::java::Object::Object(LocalObject && o)
```

AST · строки 38–38

```
38 Инициализирует — : obj_(std::move(o))
38 Пустое тело функции.
```

<a id="sym-1820104"></a>

## gamesdk::jni::java::Object::Object

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 39 · function

```
gamesdk::jni::java::Object::Object(jobject o)
```

AST · строки 39–46

```
42 Если (!RawExceptionCheck())
43   Записывает в obj_ значение o
44   Вызывает obj_.Cast()
```

<a id="sym-1820105"></a>

## gamesdk::jni::java::Object::valid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 47 · function

```
bool gamesdk::jni::java::Object::valid() const
```

AST · строки 47–47

```
47 Возвращает !obj_.ClassIsNull()
```

<a id="sym-1820106"></a>

## gamesdk::jni::java::Object::CallVVMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 48 · function

```
void gamesdk::jni::java::Object::CallVVMethod(const char * name)
```

AST · строки 48–48

```
48 Вызывает obj_.CallVoidMethod(name, "()V")
```

<a id="sym-1820107"></a>

## gamesdk::jni::java::Object::CallIVMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 49 · function

```
void gamesdk::jni::java::Object::CallIVMethod(const char * name,int a)
```

AST · строки 49–51

```
50 Вызывает obj_.CallVoidMethod(name, "(I)V", a)
```

<a id="sym-1820108"></a>

## gamesdk::jni::java::Object::CallVIMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 52 · function

```
int gamesdk::jni::java::Object::CallVIMethod(const char * name)
```

AST · строки 52–54

```
53 Возвращает obj_.CallIntMethod(name, "()I")
```

<a id="sym-1820109"></a>

## gamesdk::jni::java::Object::CallIIMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 55 · function

```
int gamesdk::jni::java::Object::CallIIMethod(const char * name,const int a)
```

AST · строки 55–57

```
56 Возвращает obj_.CallIntMethod(name, "(I)I", a)
```

<a id="sym-1820110"></a>

## gamesdk::jni::java::Object::CallZVMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 58 · function

```
void gamesdk::jni::java::Object::CallZVMethod(const char * name,bool a)
```

AST · строки 58–60

```
59 Вызывает obj_.CallVoidMethod(name, "(Z)V", a)
```

<a id="sym-1820111"></a>

## gamesdk::jni::java::Object::CallSVMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 61 · function

```
void gamesdk::jni::java::Object::CallSVMethod(const char * name,const char * a)
```

AST · строки 61–63

```
62 Вызывает obj_.CallVoidMethod(name, "(Ljava/lang/String;)V", String(a).J())
```

<a id="sym-1820112"></a>

## gamesdk::jni::java::Object::CallVSMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 64 · function

```
String gamesdk::jni::java::Object::CallVSMethod(const char * name)
```

AST · строки 64–66

```
65 Возвращает obj_.CallStringMethod(name, "()Ljava/lang/String;")
```

<a id="sym-1820113"></a>

## gamesdk::jni::java::Object::CallSSVMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 67 · function

```
void gamesdk::jni::java::Object::CallSSVMethod(const char * name,const char * a,const char * b)
```

AST · строки 67–70

```
68 Вызывает obj_.CallVoidMethod(name, "(Ljava/lang/String;Ljava/lang/String;)V", String(a).J(), String(b).J())
```

<a id="sym-1820114"></a>

## gamesdk::jni::java::Object::CallAOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 71 · function

```
Object gamesdk::jni::java::Object::CallAOMethod(const char * name,const char * returnClass)
```

AST · строки 71–76

```
72 Объявляет — std::stringstream str;
73 Операция — str << "()[L" << returnClass << ";"
74 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str());
75 Возвращает Object(o)
```

<a id="sym-1820115"></a>

## gamesdk::jni::java::Object::CallVOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 77 · function

```
Object gamesdk::jni::java::Object::CallVOMethod(const char * name,const char * returnClass)
```

AST · строки 77–82

```
78 Объявляет — std::stringstream str;
79 Операция — str << "()L" << returnClass << ";"
80 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str());
81 Возвращает Object(o)
```

<a id="sym-1820116"></a>

## gamesdk::jni::java::Object::CallIOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 83 · function

```
Object gamesdk::jni::java::Object::CallIOMethod(const char * name,int a,const char * returnClass)
```

AST · строки 83–88

```
84 Объявляет — std::stringstream str;
85 Операция — str << "(I)L" << returnClass << ";"
86 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str(), a);
87 Возвращает Object(o)
```

<a id="sym-1820117"></a>

## gamesdk::jni::java::Object::CallOVMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 89 · function

```
void gamesdk::jni::java::Object::CallOVMethod(const char * name,const char * parameterClassA,const Object & a)
```

AST · строки 89–94

```
91 Объявляет — std::stringstream str;
92 Операция — str << "(L" << parameterClassA << ";)V"
93 Вызывает obj_.CallVoidMethod(name, str.str().c_str(), (jobject)a.obj_)
```

<a id="sym-1820118"></a>

## gamesdk::jni::java::Object::CallSIOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 95 · function

```
Object gamesdk::jni::java::Object::CallSIOMethod(const char * name,const char * a,int b,const char * returnClass)
```

AST · строки 95–102

```
97 Объявляет — std::stringstream str;
98 Операция — str << "(Ljava/lang/String;I)L" << returnClass << ";"
99 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str(), String(a).J(), b);
101 Возвращает Object(o)
```

<a id="sym-1820119"></a>

## gamesdk::jni::java::Object::CallOOOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 103 · function

```
Object gamesdk::jni::java::Object::CallOOOMethod(const char * name,const char * parameterClassA,const Object & a,const char * parameterClassB,const Object & b,const char * returnClass)
```

AST · строки 103–112

```
106 Объявляет — std::stringstream str;
107 Операция — str << "(L" << parameterClassA << ";L" << parameterClassB << ";)L" << returnClass << ";"
109 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str(), (jobject)a.obj_, (jobject)b.obj_);
111 Возвращает Object(o)
```

<a id="sym-1820120"></a>

## gamesdk::jni::java::Object::CallSIIMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 113 · function

```
int gamesdk::jni::java::Object::CallSIIMethod(const char * name,const char * a,const int b)
```

AST · строки 113–118

```
114 Объявляет — std::stringstream str;
115 Операция — str << "(Ljava/lang/String;I)I"
116 Возвращает obj_.CallIntMethod(name, "(Ljava/lang/String;I)I", String(a).J(), b)
```

<a id="sym-1820121"></a>

## gamesdk::jni::java::Object::CallSIIOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 119 · function

```
Object gamesdk::jni::java::Object::CallSIIOMethod(const char * name,const char * a,int b,int c,const char * returnClass)
```

AST · строки 119–126

```
121 Объявляет — std::stringstream str;
122 Операция — str << "(Ljava/lang/String;II)L" << returnClass << ";"
123 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str(), String(a).J(), b, c);
125 Возвращает Object(o)
```

<a id="sym-1820122"></a>

## gamesdk::jni::java::Object::CallSOMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 127 · function

```
Object gamesdk::jni::java::Object::CallSOMethod(const char * name,const char * a,const char * returnClass)
```

AST · строки 127–134

```
129 Объявляет — std::stringstream str;
130 Операция — str << "(Ljava/lang/String;)L" << returnClass << ";"
131 Объявляет — jobject o = obj_.CallObjectMethod(name, str.str().c_str(), String(a).J());
133 Возвращает Object(o)
```

<a id="sym-1820123"></a>

## gamesdk::jni::java::Object::CallVZMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 135 · function

```
bool gamesdk::jni::java::Object::CallVZMethod(const char * name)
```

AST · строки 135–137

```
136 Возвращает obj_.CallBooleanMethod(name, "()Z")
```

<a id="sym-1820124"></a>

## gamesdk::jni::java::Object::IsNull

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 138 · function

```
bool gamesdk::jni::java::Object::IsNull() const
```

Возвращает результат obj_.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает obj_.IsNull()
```

<a id="sym-1820125"></a>

## gamesdk::jni::java::io::OutputStream::OutputStream

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 145 · function

```
gamesdk::jni::java::io::OutputStream::OutputStream(Object && o)
```

AST · строки 145–145

```
145 Инициализирует — : Object(std::move(o))
145 Пустое тело функции.
```

<a id="sym-1820126"></a>

## gamesdk::jni::java::io::OutputStream::close

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 146 · function

```
void gamesdk::jni::java::io::OutputStream::close()
```

Передаёт управление CallVVMethod с аргументами "close". Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает CallVVMethod("close")
```

<a id="sym-1820127"></a>

## gamesdk::jni::java::io::OutputStreamWriter::OutputStreamWriter

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 151 · function

```
gamesdk::jni::java::io::OutputStreamWriter::OutputStreamWriter(OutputStream & o,const std::string & s)
```

AST · строки 151–154

```
152 Инициализирует — : Object("java/io/OutputStreamWriter", "(Ljava/io/OutputStream;Ljava/lang/String;)V", (jobject)o.obj_, String(s.c_str()).J())
154 Пустое тело функции.
```

<a id="sym-1820128"></a>

## gamesdk::jni::java::io::Writer::Writer

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 159 · function

```
gamesdk::jni::java::io::Writer::Writer(Object && o)
```

AST · строки 159–159

```
159 Инициализирует — : Object(std::move(o))
159 Пустое тело функции.
```

<a id="sym-1820129"></a>

## gamesdk::jni::java::io::Writer::write

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 160 · function

```
void gamesdk::jni::java::io::Writer::write(const std::string & s)
```

AST · строки 160–160

```
160 Вызывает CallSVMethod("write", s.c_str())
```

<a id="sym-1820130"></a>

## gamesdk::jni::java::io::Writer::flush

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 161 · function

```
void gamesdk::jni::java::io::Writer::flush()
```

Передаёт управление CallVVMethod с аргументами "flush". Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает CallVVMethod("flush")
```

<a id="sym-1820131"></a>

## gamesdk::jni::java::io::Writer::close

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 162 · function

```
void gamesdk::jni::java::io::Writer::close()
```

Передаёт управление CallVVMethod с аргументами "close". Сам вызов записан как отдельная инструкция.

AST · строки 162–162

```
162 Вызывает CallVVMethod("close")
```

<a id="sym-1820132"></a>

## gamesdk::jni::java::io::BufferedWriter::BufferedWriter

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 167 · function

```
gamesdk::jni::java::io::BufferedWriter::BufferedWriter(const Writer & w)
```

AST · строки 167–169

```
168 Инициализирует — : Writer(Object("java/io/BufferedWriter", "(Ljava/io/Writer;)V", (jobject)w.obj_))
169 Пустое тело функции.
```

<a id="sym-1820133"></a>

## gamesdk::jni::java::io::InputStream::InputStream

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 174 · function

```
gamesdk::jni::java::io::InputStream::InputStream(Object && o)
```

AST · строки 174–174

```
174 Инициализирует — : Object(std::move(o))
174 Пустое тело функции.
```

<a id="sym-1820134"></a>

## gamesdk::jni::java::io::InputStream::close

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 175 · function

```
void gamesdk::jni::java::io::InputStream::close()
```

Передаёт управление CallVVMethod с аргументами "close". Сам вызов записан как отдельная инструкция.

AST · строки 175–175

```
175 Вызывает CallVVMethod("close")
```

<a id="sym-1820135"></a>

## gamesdk::jni::java::io::Reader::Reader

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 180 · function

```
gamesdk::jni::java::io::Reader::Reader(Object && o)
```

AST · строки 180–180

```
180 Инициализирует — : Object(std::move(o))
180 Пустое тело функции.
```

<a id="sym-1820136"></a>

## gamesdk::jni::java::io::Reader::readLine

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 181 · function

```
jni::String gamesdk::jni::java::io::Reader::readLine()
```

Возвращает результат CallVSMethod с аргументами "readLine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает CallVSMethod("readLine")
```

<a id="sym-1820137"></a>

## gamesdk::jni::java::io::Reader::close

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 182 · function

```
void gamesdk::jni::java::io::Reader::close()
```

Передаёт управление CallVVMethod с аргументами "close". Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает CallVVMethod("close")
```

<a id="sym-1820138"></a>

## gamesdk::jni::java::io::InputStreamReader::InputStreamReader

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 187 · function

```
gamesdk::jni::java::io::InputStreamReader::InputStreamReader(const InputStream & is,const std::string & s)
```

AST · строки 187–190

```
188 Инициализирует — : Reader(Object("java/io/InputStreamReader", "(Ljava/io/InputStream;Ljava/lang/String;)V", (jobject)is.obj_, String(s.c_str()).J()))
190 Пустое тело функции.
```

<a id="sym-1820139"></a>

## gamesdk::jni::java::io::BufferedReader::BufferedReader

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 195 · function

```
gamesdk::jni::java::io::BufferedReader::BufferedReader(const Reader & r)
```

AST · строки 195–197

```
196 Инициализирует — : Reader(Object("java/io/BufferedReader", "(Ljava/io/Reader;)V", (jobject)r.obj_))
197 Пустое тело функции.
```

<a id="sym-1820140"></a>

## gamesdk::jni::java::io::File::File

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 202 · function

```
gamesdk::jni::java::io::File::File(Object && o)
```

AST · строки 202–202

```
202 Инициализирует — : Object(std::move(o))
202 Пустое тело функции.
```

<a id="sym-1820141"></a>

## gamesdk::jni::java::io::File::getPath

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 203 · function

```
jni::String gamesdk::jni::java::io::File::getPath()
```

Возвращает результат CallVSMethod с аргументами "getPath". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает CallVSMethod("getPath")
```

<a id="sym-1820142"></a>

## gamesdk::jni::java::util::UUID::UUID

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 212 · function

```
gamesdk::jni::java::util::UUID::UUID(LocalObject && o)
```

AST · строки 212–212

```
212 Инициализирует — : Object(std::move(o))
212 Пустое тело функции.
```

<a id="sym-1820143"></a>

## gamesdk::jni::java::util::UUID::randomUUID

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 213 · function

```
UUID gamesdk::jni::java::util::UUID::randomUUID()
```

AST · строки 213–218

```
214 Объявляет — LocalObject obj(nullptr, Env()->FindClass("java/util/UUID"));
215 Объявляет — auto o = obj.CallStaticObjectMethod("randomUUID", "()Ljava/util/UUID;");
216 Вызывает obj.SetObj(o)
217 Возвращает obj
```

<a id="sym-1820144"></a>

## gamesdk::jni::java::util::UUID::toString

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 219 · function

```
jni::String gamesdk::jni::java::util::UUID::toString()
```

Возвращает результат CallVSMethod с аргументами "toString". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает CallVSMethod("toString")
```

<a id="sym-1820145"></a>

## gamesdk::jni::java::util::List::List

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 224 · function

```
gamesdk::jni::java::util::List::List(Object && o)
```

AST · строки 224–224

```
224 Инициализирует — : Object(std::move(o))
224 Пустое тело функции.
```

<a id="sym-1820146"></a>

## gamesdk::jni::java::util::List::get

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 225 · function

```
java::Object gamesdk::jni::java::util::List::get(int index)
```

Возвращает результат CallIOMethod с аргументами "get", index, "java/lang/Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает CallIOMethod("get", index, "java/lang/Object")
```

<a id="sym-1820147"></a>

## gamesdk::jni::java::util::List::isEmpty

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 228 · function

```
bool gamesdk::jni::java::util::List::isEmpty()
```

Возвращает результат CallVZMethod с аргументами "isEmpty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает CallVZMethod("isEmpty")
```

<a id="sym-1820148"></a>

## gamesdk::jni::java::util::List::toString

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 229 · function

```
jni::String gamesdk::jni::java::util::List::toString()
```

Возвращает результат CallVSMethod с аргументами "toString". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает CallVSMethod("toString")
```

<a id="sym-1820149"></a>

## gamesdk::jni::java::net::URLConnection::URLConnection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 238 · function

```
gamesdk::jni::java::net::URLConnection::URLConnection(Object && o)
```

AST · строки 238–238

```
238 Инициализирует — : Object(std::move(o))
238 Пустое тело функции.
```

<a id="sym-1820150"></a>

## gamesdk::jni::java::net::HttpURLConnection::HttpURLConnection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 243 · function

```
gamesdk::jni::java::net::HttpURLConnection::HttpURLConnection(URLConnection && u)
```

AST · строки 243–245

```
243 Инициализирует — : URLConnection(std::move(u))
244 Вызывает obj_.Cast("java/net/HttpURLConnection")
```

<a id="sym-1820151"></a>

## gamesdk::jni::java::net::HttpURLConnection::setRequestMethod

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 246 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setRequestMethod(const std::string & method)
```

AST · строки 246–248

```
247 Вызывает CallSVMethod("setRequestMethod", method.c_str())
```

<a id="sym-1820152"></a>

## gamesdk::jni::java::net::HttpURLConnection::setConnectTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 249 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setConnectTimeout(int t)
```

Передаёт управление CallIVMethod с аргументами "setConnectTimeout", t. Сам вызов записан как отдельная инструкция.

AST · строки 249–249

```
249 Вызывает CallIVMethod("setConnectTimeout", t)
```

<a id="sym-1820153"></a>

## gamesdk::jni::java::net::HttpURLConnection::setReadTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 250 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setReadTimeout(int timeout)
```

Передаёт управление CallIVMethod с аргументами "setReadTimeout", timeout. Сам вызов записан как отдельная инструкция.

AST · строки 250–252

```
251 Вызывает CallIVMethod("setReadTimeout", timeout)
```

<a id="sym-1820154"></a>

## gamesdk::jni::java::net::HttpURLConnection::setDoOutput

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 253 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setDoOutput(bool d)
```

Передаёт управление CallZVMethod с аргументами "setDoOutput", d. Сам вызов записан как отдельная инструкция.

AST · строки 253–253

```
253 Вызывает CallZVMethod("setDoOutput", d)
```

<a id="sym-1820155"></a>

## gamesdk::jni::java::net::HttpURLConnection::setDoInput

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 254 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setDoInput(bool d)
```

Передаёт управление CallZVMethod с аргументами "setDoInput", d. Сам вызов записан как отдельная инструкция.

AST · строки 254–254

```
254 Вызывает CallZVMethod("setDoInput", d)
```

<a id="sym-1820156"></a>

## gamesdk::jni::java::net::HttpURLConnection::setUseCaches

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 255 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setUseCaches(bool d)
```

Передаёт управление CallZVMethod с аргументами "setUseCaches", d. Сам вызов записан как отдельная инструкция.

AST · строки 255–255

```
255 Вызывает CallZVMethod("setUseCaches", d)
```

<a id="sym-1820157"></a>

## gamesdk::jni::java::net::HttpURLConnection::setRequestProperty

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 256 · function

```
void gamesdk::jni::java::net::HttpURLConnection::setRequestProperty(const std::string & name,const std::string & value)
```

AST · строки 256–258

```
257 Вызывает CallSSVMethod("setRequestProperty", name.c_str(), value.c_str())
```

<a id="sym-1820158"></a>

## gamesdk::jni::java::net::HttpURLConnection::getOutputStream

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 259 · function

```
io::OutputStream gamesdk::jni::java::net::HttpURLConnection::getOutputStream()
```

Возвращает результат CallVOMethod с аргументами "getOutputStream", "java/io/OutputStream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–261

```
260 Возвращает CallVOMethod("getOutputStream", "java/io/OutputStream")
```

<a id="sym-1820159"></a>

## gamesdk::jni::java::net::HttpURLConnection::connect

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 262 · function

```
void gamesdk::jni::java::net::HttpURLConnection::connect()
```

Передаёт управление CallVVMethod с аргументами "connect". Сам вызов записан как отдельная инструкция.

AST · строки 262–262

```
262 Вызывает CallVVMethod("connect")
```

<a id="sym-1820160"></a>

## gamesdk::jni::java::net::HttpURLConnection::disconnect

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 263 · function

```
void gamesdk::jni::java::net::HttpURLConnection::disconnect()
```

Передаёт управление CallVVMethod с аргументами "disconnect". Сам вызов записан как отдельная инструкция.

AST · строки 263–263

```
263 Вызывает CallVVMethod("disconnect")
```

<a id="sym-1820161"></a>

## gamesdk::jni::java::net::HttpURLConnection::getResponseCode

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 264 · function

```
int gamesdk::jni::java::net::HttpURLConnection::getResponseCode()
```

Возвращает результат CallVIMethod с аргументами "getResponseCode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает CallVIMethod("getResponseCode")
```

<a id="sym-1820162"></a>

## gamesdk::jni::java::net::HttpURLConnection::getResponseMessage

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 265 · function

```
jni::String gamesdk::jni::java::net::HttpURLConnection::getResponseMessage()
```

Возвращает результат CallVSMethod с аргументами "getResponseMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–267

```
266 Возвращает CallVSMethod("getResponseMessage")
```

<a id="sym-1820163"></a>

## gamesdk::jni::java::net::HttpURLConnection::getInputStream

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 268 · function

```
io::InputStream gamesdk::jni::java::net::HttpURLConnection::getInputStream()
```

Возвращает результат CallVOMethod с аргументами "getInputStream", "java/io/InputStream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает CallVOMethod("getInputStream", "java/io/InputStream")
```

<a id="sym-1820164"></a>

## gamesdk::jni::java::net::URL::URL

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 275 · function

```
gamesdk::jni::java::net::URL::URL(LocalObject o)
```

AST · строки 275–275

```
275 Инициализирует — : Object(o)
275 Пустое тело функции.
```

<a id="sym-1820165"></a>

## gamesdk::jni::java::net::URL::URL

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 276 · function

```
gamesdk::jni::java::net::URL::URL(const std::string & s)
```

AST · строки 276–278

```
277 Инициализирует — : Object("java/net/URL", "(Ljava/lang/String;)V", String(s.c_str()).J())
278 Пустое тело функции.
```

<a id="sym-1820166"></a>

## gamesdk::jni::java::net::URL::openConnection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 279 · function

```
URLConnection gamesdk::jni::java::net::URL::openConnection()
```

AST · строки 279–282

```
280 Возвращает URLConnection(Object(obj_.CallObjectMethod( "openConnection", "()Ljava/net/URLConnection;")))
```

<a id="sym-1820167"></a>

## gamesdk::jni::java::security::MessageDigest::MessageDigest

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 291 · function

```
gamesdk::jni::java::security::MessageDigest::MessageDigest(const std::string & instance)
```

AST · строки 291–298

```
291 Инициализирует — : java::Object(nullptr)
292 Объявляет — LocalObject temp(nullptr, FindClass("java/security/MessageDigest"));
293 Объявляет — auto o = temp.CallStaticObjectMethod( "getInstance", "(Ljava/lang/String;)Ljava/security/MessageDigest;", String(instance.c_str()).J());
296 Вызывает temp.SetObj(o)
297 Записывает в obj_ значение std::move(temp)
```

<a id="sym-1820168"></a>

## gamesdk::jni::java::security::MessageDigest::digest

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 299 · function

```
std::vector<unsigned char> gamesdk::jni::java::security::MessageDigest::digest(const std::vector<unsigned char> & bs) const
```

AST · строки 299–309

```
301 Объявляет — auto env = Env();
302 Объявляет — jbyteArray jbs = env->NewByteArray(bs.size());
303 Вызывает env->SetByteArrayRegion(jbs, 0, bs.size(), reinterpret_cast<const jbyte*>(bs.data()))
305 Объявляет — jbyteArray out = reinterpret_cast<jbyteArray>( obj_.CallObjectMethod("digest", "([B)[B", jbs));
307 Вызывает env->DeleteLocalRef(jbs)
308 Возвращает GetByteArrayBytesAndDeleteRef(out)
```

<a id="sym-1820169"></a>

## gamesdk::jni::android::content::pm::FeatureInfo::FeatureInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 324 · function

```
gamesdk::jni::android::content::pm::FeatureInfo::FeatureInfo(java::Object && o)
```

AST · строки 324–330

```
324 Инициализирует — : java::Object(std::move(o))
325 Объявляет — jni::String jname( (jstring)obj_.GetObjectField("name", "Ljava/lang/String;") .ObjNewRef());
328 Если (jname.J() != nullptr)
328   Записывает в name значение jname.C()
329 Записывает в reqGlEsVersion значение obj_.GetIntField("reqGlEsVersion")
```

<a id="sym-1820170"></a>

## gamesdk::jni::android::content::pm::ApplicationInfo::ApplicationInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 339 · function

```
gamesdk::jni::android::content::pm::ApplicationInfo::ApplicationInfo(java::Object && o)
```

AST · строки 339–339

```
339 Инициализирует — : java::Object(std::move(o))
339 Пустое тело функции.
```

<a id="sym-1820171"></a>

## gamesdk::jni::android::content::pm::ApplicationInfo::flags

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 340 · function

```
int gamesdk::jni::android::content::pm::ApplicationInfo::flags() const
```

Возвращает результат obj_.GetIntField с аргументами "flags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает obj_.GetIntField("flags")
```

<a id="sym-1820172"></a>

## gamesdk::jni::android::content::pm::PackageInfo::PackageInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 346 · function

```
gamesdk::jni::android::content::pm::PackageInfo::PackageInfo(java::Object && o)
```

AST · строки 346–346

```
346 Инициализирует — : java::Object(std::move(o))
346 Пустое тело функции.
```

<a id="sym-1820173"></a>

## gamesdk::jni::android::content::pm::PackageInfo::signatures

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 348 · function

```
std::vector<Signature> gamesdk::jni::android::content::pm::PackageInfo::signatures() const
```

AST · строки 348–366

```
349 Объявляет — auto env = Env();
350 Объявляет — auto jsigs = obj_.GetObjectField("signatures", "[Landroid/content/pm/Signature;");
352 Объявляет — jobjectArray sigs = jsigs.AsObjectArray();
353 Если (sigs == nullptr)
353   Возвращает {}
354 Объявляет — int n = env->GetArrayLength(sigs);
355 Если (n > 0)
356   Объявляет — std::vector<std::vector<unsigned char>> ret;
357   Цикл — for (int i = 0; i < n; ++i)
358     Объявляет — Object sig(env->GetObjectArrayElement(sigs, i));
359     Объявляет — jbyteArray bytes = reinterpret_cast<jbyteArray>( sig.obj_.CallObjectMethod("toByteArray", "()[B"));
361     Вызывает ret.push_back(GetByteArrayBytesAndDeleteRef(bytes))
363   Возвращает ret
364 Иначе
365   Возвращает {}
```

<a id="sym-1820174"></a>

## gamesdk::jni::android::content::pm::PackageInfo::versionCode

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 367 · function

```
int gamesdk::jni::android::content::pm::PackageInfo::versionCode() const
```

Возвращает результат obj_.GetIntField с аргументами "versionCode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает obj_.GetIntField("versionCode")
```

<a id="sym-1820175"></a>

## gamesdk::jni::android::content::pm::PackageInfo::applicationInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 368 · function

```
ApplicationInfo gamesdk::jni::android::content::pm::PackageInfo::applicationInfo() const
```

AST · строки 368–372

```
369 Объявляет — auto appInfo = obj_.GetObjectField( "applicationInfo", "[Landroid/content/pm/ApplicationInfo;");
371 Возвращает ApplicationInfo(std::move(appInfo))
```

<a id="sym-1820176"></a>

## gamesdk::jni::android::content::pm::PackageManager::PackageManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 377 · function

```
gamesdk::jni::android::content::pm::PackageManager::PackageManager(java::Object && o)
```

AST · строки 377–377

```
377 Инициализирует — : java::Object(std::move(o))
377 Пустое тело функции.
```

<a id="sym-1820177"></a>

## gamesdk::jni::android::content::pm::PackageManager::getPackageInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 379 · function

```
PackageInfo gamesdk::jni::android::content::pm::PackageManager::getPackageInfo(const std::string & name,int flags)
```

AST · строки 379–382

```
380 Возвращает CallSIOMethod("getPackageInfo", name.c_str(), flags, "android/content/pm/PackageInfo")
```

<a id="sym-1820178"></a>

## gamesdk::jni::android::content::pm::PackageManager::getSystemAvailableFeatures

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 383 · function

```
std::vector<FeatureInfo> gamesdk::jni::android::content::pm::PackageManager::getSystemAvailableFeatures()
```

AST · строки 383–398

```
384 Объявляет — auto env = Env();
385 Объявляет — auto jfeatures = CallAOMethod("getSystemAvailableFeatures", "android/content/pm/FeatureInfo");
387 Если (jfeatures.obj_.IsNull())
387   Возвращает {}
388 Объявляет — jobjectArray features = jfeatures.obj_.AsObjectArray();
389 Объявляет — int n = env->GetArrayLength(features);
390 Объявляет — std::vector<FeatureInfo> ret;
391 Если (n > 0)
392   Цикл — for (int i = 0; i < n; ++i)
393     Объявляет — FeatureInfo f(Object(env->GetObjectArrayElement(features, i)));
394     Вызывает ret.push_back(std::move(f))
397 Возвращает ret
```

<a id="sym-1820179"></a>

## gamesdk::jni::android::content::res::AssetManager::AssetManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 407 · function

```
gamesdk::jni::android::content::res::AssetManager::AssetManager(java::Object && o)
```

AST · строки 407–407

```
407 Инициализирует — : java::Object(std::move(o))
407 Пустое тело функции.
```

<a id="sym-1820180"></a>

## gamesdk::jni::android::content::Intent::Intent

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 416 · function

```
gamesdk::jni::android::content::Intent::Intent(java::Object && o)
```

AST · строки 416–416

```
416 Инициализирует — : java::Object(std::move(o))
416 Пустое тело функции.
```

<a id="sym-1820181"></a>

## gamesdk::jni::android::content::Intent::getIntExtra

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 417 · function

```
int gamesdk::jni::android::content::Intent::getIntExtra(const char * name,int defaultValue)
```

Возвращает результат CallSIIMethod с аргументами "getIntExtra", name, defaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–419

```
418 Возвращает CallSIIMethod("getIntExtra", name, defaultValue)
```

<a id="sym-1820182"></a>

## gamesdk::jni::android::content::IntentFilter::IntentFilter

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 424 · function

```
gamesdk::jni::android::content::IntentFilter::IntentFilter(jobject o)
```

AST · строки 424–424

```
424 Инициализирует — : java::Object(o)
424 Пустое тело функции.
```

<a id="sym-1820183"></a>

## gamesdk::jni::android::content::IntentFilter::IntentFilter

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 425 · function

```
gamesdk::jni::android::content::IntentFilter::IntentFilter(const char * action)
```

AST · строки 425–427

```
426 Инициализирует — : Object("android/content/IntentFilter", "(Ljava/lang/String;)V", String(action).J())
427 Пустое тело функции.
```

<a id="sym-1820184"></a>

## gamesdk::jni::android::content::BroadcastReceiver::BroadcastReceiver

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 432 · function

```
gamesdk::jni::android::content::BroadcastReceiver::BroadcastReceiver(java::Object && o)
```

AST · строки 432–432

```
432 Инициализирует — : java::Object(std::move(o))
432 Пустое тело функции.
```

<a id="sym-1820185"></a>

## gamesdk::jni::android::content::Context::Context

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 441 · function

```
gamesdk::jni::android::content::Context::Context(jobject o)
```

AST · строки 441–441

```
441 Инициализирует — : java::Object(o)
441 Пустое тело функции.
```

<a id="sym-1820186"></a>

## gamesdk::jni::android::content::Context::getPackageManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 442 · function

```
pm::PackageManager gamesdk::jni::android::content::Context::getPackageManager()
```

Возвращает результат CallVOMethod с аргументами "getPackageManager", "android/content/pm/PackageManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
443 Возвращает CallVOMethod("getPackageManager", "android/content/pm/PackageManager")
```

<a id="sym-1820187"></a>

## gamesdk::jni::android::content::Context::getPackageName

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 446 · function

```
jni::String gamesdk::jni::android::content::Context::getPackageName()
```

Возвращает результат CallVSMethod с аргументами "getPackageName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает CallVSMethod("getPackageName")
```

<a id="sym-1820188"></a>

## gamesdk::jni::android::content::Context::getAssets

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 447 · function

```
res::AssetManager gamesdk::jni::android::content::Context::getAssets()
```

Возвращает результат CallVOMethod с аргументами "getAssets", "android/content/res/AssetManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–449

```
448 Возвращает CallVOMethod("getAssets", "android/content/res/AssetManager")
```

<a id="sym-1820189"></a>

## gamesdk::jni::android::content::Context::getCacheDir

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 450 · function

```
java::io::File gamesdk::jni::android::content::Context::getCacheDir()
```

Возвращает результат CallVOMethod с аргументами "getCacheDir", "java/io/File". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает CallVOMethod("getCacheDir", "java/io/File")
```

<a id="sym-1820190"></a>

## gamesdk::jni::android::content::Context::getSystemService

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 453 · function

```
java::Object gamesdk::jni::android::content::Context::getSystemService(const char * name)
```

Возвращает результат CallSOMethod с аргументами "getSystemService", name, "java/lang/Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–455

```
454 Возвращает CallSOMethod("getSystemService", name, "java/lang/Object")
```

<a id="sym-1820191"></a>

## gamesdk::jni::android::content::Context::registerReceiver

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 456 · function

```
java::Object gamesdk::jni::android::content::Context::registerReceiver(BroadcastReceiver & broadcastReceiver,IntentFilter & intentFilter)
```

Возвращает результат CallOOOMethod с аргументами "registerReceiver", "android/content/BroadcastReceiver", broadcastReceiver, "android/content/IntentFilter", intentFilter, "android/content/Intent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–462

```
458 Возвращает CallOOOMethod("registerReceiver", "android/content/BroadcastReceiver", broadcastReceiver, "android/content/IntentFilter", intentFilter, "android/content/Intent")
```

<a id="sym-1820192"></a>

## gamesdk::jni::android::os::DebugClass::getNativeHeapAllocatedSize

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 473 · function

```
uint64_t gamesdk::jni::android::os::DebugClass::getNativeHeapAllocatedSize()
```

AST · строки 473–485

```
474 Объявляет — JNIEnv* env = Env();
475 Если (env != nullptr)
476   Объявляет — LocalObject obj;
477   Вызывает obj.Cast("android/os/Debug")
478   Объявляет — jclass clz = obj;
479   Объявляет — jmethodID method = env->GetStaticMethodID( clz, "getNativeHeapAllocatedSize", "()J");
481   Если (method != NULL)
482     Возвращает (uint64_t)env->CallStaticLongMethod(clz, method)
484 Возвращает 0
```

<a id="sym-1820193"></a>

## gamesdk::jni::android::os::DebugClass::getNativeHeapFreeSize

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 487 · function

```
uint64_t gamesdk::jni::android::os::DebugClass::getNativeHeapFreeSize()
```

AST · строки 487–499

```
488 Объявляет — JNIEnv* env = Env();
489 Если (env != nullptr)
490   Объявляет — LocalObject obj;
491   Вызывает obj.Cast("android/os/Debug")
492   Объявляет — jclass clz = obj;
493   Объявляет — jmethodID method = env->GetStaticMethodID(clz, "getNativeHeapFreeSize", "()J");
495   Если (method != NULL)
496     Возвращает (uint64_t)env->CallStaticLongMethod(clz, method)
498 Возвращает 0
```

<a id="sym-1820194"></a>

## gamesdk::jni::android::os::DebugClass::getNativeHeapSize

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 501 · function

```
uint64_t gamesdk::jni::android::os::DebugClass::getNativeHeapSize()
```

AST · строки 501–513

```
502 Объявляет — JNIEnv* env = Env();
503 Если (env != nullptr)
504   Объявляет — LocalObject obj;
505   Вызывает obj.Cast("android/os/Debug")
506   Объявляет — jclass clz = obj;
507   Объявляет — jmethodID method = env->GetStaticMethodID(clz, "getNativeHeapSize", "()J");
509   Если (method != NULL)
510     Возвращает (uint64_t)env->CallStaticLongMethod(clz, method)
512 Возвращает 0
```

<a id="sym-1820195"></a>

## gamesdk::jni::android::os::DebugClass::getPss

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 515 · function

```
uint64_t gamesdk::jni::android::os::DebugClass::getPss()
```

AST · строки 515–526

```
516 Объявляет — JNIEnv* env = Env();
517 Если (env != nullptr)
518   Объявляет — LocalObject obj;
519   Вызывает obj.Cast("android/os/Debug")
520   Объявляет — jclass clz = obj;
521   Объявляет — jmethodID method = env->GetStaticMethodID(clz, "getPss", "()J");
522   Если (method != NULL)
523     Возвращает (uint64_t)env->CallStaticLongMethod(clz, method)
525 Возвращает 0
```

<a id="sym-1820196"></a>

## gamesdk::jni::android::os::Build::MODEL

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 533 · function

```
jni::String gamesdk::jni::android::os::Build::MODEL()
```

Возвращает результат GetStaticStringField с аргументами class_name, "MODEL". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–535

```
534 Возвращает GetStaticStringField(class_name, "MODEL")
```

<a id="sym-1820197"></a>

## gamesdk::jni::android::os::Build::BRAND

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 536 · function

```
jni::String gamesdk::jni::android::os::Build::BRAND()
```

Возвращает результат GetStaticStringField с аргументами class_name, "BRAND". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–538

```
537 Возвращает GetStaticStringField(class_name, "BRAND")
```

<a id="sym-1820198"></a>

## gamesdk::jni::android::os::Build::PRODUCT

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 539 · function

```
jni::String gamesdk::jni::android::os::Build::PRODUCT()
```

Возвращает результат GetStaticStringField с аргументами class_name, "PRODUCT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–541

```
540 Возвращает GetStaticStringField(class_name, "PRODUCT")
```

<a id="sym-1820199"></a>

## gamesdk::jni::android::os::Build::DEVICE

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 542 · function

```
jni::String gamesdk::jni::android::os::Build::DEVICE()
```

Возвращает результат GetStaticStringField с аргументами class_name, "DEVICE". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–544

```
543 Возвращает GetStaticStringField(class_name, "DEVICE")
```

<a id="sym-1820200"></a>

## gamesdk::jni::android::os::Build::FINGERPRINT

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 545 · function

```
jni::String gamesdk::jni::android::os::Build::FINGERPRINT()
```

Возвращает результат GetStaticStringField с аргументами class_name, "FINGERPRINT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–547

```
546 Возвращает GetStaticStringField(class_name, "FINGERPRINT")
```

<a id="sym-1820201"></a>

## gamesdk::jni::android::os::Build::SOC_MODEL

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 548 · function

```
jni::String gamesdk::jni::android::os::Build::SOC_MODEL()
```

Возвращает результат GetStaticStringField с аргументами class_name, "SOC_MODEL". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–550

```
549 Возвращает GetStaticStringField(class_name, "SOC_MODEL")
```

<a id="sym-1820202"></a>

## gamesdk::jni::android::os::Build::SOC_MANUFACTURER

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 551 · function

```
jni::String gamesdk::jni::android::os::Build::SOC_MANUFACTURER()
```

Возвращает результат GetStaticStringField с аргументами class_name, "SOC_MANUFACTURER". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–553

```
552 Возвращает GetStaticStringField(class_name, "SOC_MANUFACTURER")
```

<a id="sym-1820203"></a>

## gamesdk::jni::android::os::Process::myPid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 558 · function

```
int gamesdk::jni::android::os::Process::myPid()
```

AST · строки 558–569

```
559 Объявляет — JNIEnv* env = Env();
560 Если (env != nullptr)
561   Объявляет — LocalObject obj;
562   Вызывает obj.Cast("android/os/Process")
563   Объявляет — jclass clz = obj;
564   Объявляет — jmethodID method = env->GetStaticMethodID(clz, "myPid", "()I");
565   Если (method != NULL)
566     Возвращает (uint64_t)env->CallStaticIntMethod(clz, method)
568 Возвращает 0
```

<a id="sym-1820204"></a>

## gamesdk::jni::android::os::BatteryManager::BatteryManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 578 · function

```
gamesdk::jni::android::os::BatteryManager::BatteryManager(java::Object && o)
```

AST · строки 578–578

```
578 Инициализирует — : java::Object(std::move(o))
578 Пустое тело функции.
```

<a id="sym-1820205"></a>

## gamesdk::jni::android::os::BatteryManager::getIntProperty

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 579 · function

```
int gamesdk::jni::android::os::BatteryManager::getIntProperty(int id)
```

Возвращает результат CallIIMethod с аргументами "getIntProperty", id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает CallIIMethod("getIntProperty", id)
```

<a id="sym-1820206"></a>

## gamesdk::jni::android::os::PowerManager::PowerManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 584 · function

```
gamesdk::jni::android::os::PowerManager::PowerManager(java::Object && o)
```

AST · строки 584–584

```
584 Инициализирует — : java::Object(std::move(o))
584 Пустое тело функции.
```

<a id="sym-1820207"></a>

## gamesdk::jni::android::os::PowerManager::getCurrentThermalStatus

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 585 · function

```
int gamesdk::jni::android::os::PowerManager::getCurrentThermalStatus()
```

Возвращает результат CallVIMethod с аргументами "getCurrentThermalStatus". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–587

```
586 Возвращает CallVIMethod("getCurrentThermalStatus")
```

<a id="sym-1820208"></a>

## gamesdk::jni::android::os::PowerManager::isPowerSaveMode

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 588 · function

```
bool gamesdk::jni::android::os::PowerManager::isPowerSaveMode()
```

Возвращает результат CallVZMethod с аргументами "isPowerSaveMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–588

```
588 Возвращает CallVZMethod("isPowerSaveMode")
```

<a id="sym-1820209"></a>

## gamesdk::jni::android::net::ConnectivityManager::ConnectivityManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 597 · function

```
gamesdk::jni::android::net::ConnectivityManager::ConnectivityManager(java::Object && o)
```

AST · строки 597–597

```
597 Инициализирует — : java::Object(std::move(o))
597 Пустое тело функции.
```

<a id="sym-1820210"></a>

## gamesdk::jni::android::net::ConnectivityManager::isActiveNetworkMetered

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 599 · function

```
bool gamesdk::jni::android::net::ConnectivityManager::isActiveNetworkMetered()
```

Возвращает результат CallVZMethod с аргументами "isActiveNetworkMetered". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–601

```
600 Возвращает CallVZMethod("isActiveNetworkMetered")
```

<a id="sym-1820211"></a>

## gamesdk::jni::android::app::MemoryInfo::MemoryInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 610 · function

```
gamesdk::jni::android::app::MemoryInfo::MemoryInfo(java::Object && o)
```

AST · строки 610–610

```
610 Инициализирует — : java::Object(std::move(o))
610 Пустое тело функции.
```

<a id="sym-1820212"></a>

## gamesdk::jni::android::app::MemoryInfo::MemoryInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 611 · function

```
gamesdk::jni::android::app::MemoryInfo::MemoryInfo()
```

AST · строки 611–612

```
612 Инициализирует — : java::Object("android/app/ActivityManager$MemoryInfo", "()V")
612 Пустое тело функции.
```

<a id="sym-1820213"></a>

## gamesdk::jni::android::app::MemoryInfo::threshold

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 613 · function

```
int64_t gamesdk::jni::android::app::MemoryInfo::threshold() const
```

Возвращает результат obj_.GetLongField с аргументами "threshold". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–613

```
613 Возвращает obj_.GetLongField("threshold")
```

<a id="sym-1820214"></a>

## gamesdk::jni::android::app::MemoryInfo::availMem

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 614 · function

```
int64_t gamesdk::jni::android::app::MemoryInfo::availMem() const
```

Возвращает результат obj_.GetLongField с аргументами "availMem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–614

```
614 Возвращает obj_.GetLongField("availMem")
```

<a id="sym-1820215"></a>

## gamesdk::jni::android::app::MemoryInfo::lowMemory

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 615 · function

```
bool gamesdk::jni::android::app::MemoryInfo::lowMemory() const
```

Возвращает результат obj_.GetBooleanField с аргументами "lowMemory". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–615

```
615 Возвращает obj_.GetBooleanField("lowMemory")
```

<a id="sym-1820216"></a>

## gamesdk::jni::android::app::MemoryInfo::totalMem

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 616 · function

```
int64_t gamesdk::jni::android::app::MemoryInfo::totalMem() const
```

Возвращает результат obj_.GetLongField с аргументами "totalMem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–616

```
616 Возвращает obj_.GetLongField("totalMem")
```

<a id="sym-1820217"></a>

## gamesdk::jni::android::app::ActivityManager::ActivityManager

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 621 · function

```
gamesdk::jni::android::app::ActivityManager::ActivityManager(java::Object && o)
```

AST · строки 621–621

```
621 Инициализирует — : java::Object(std::move(o))
621 Пустое тело функции.
```

<a id="sym-1820218"></a>

## gamesdk::jni::android::app::ActivityManager::getMemoryInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 622 · function

```
void gamesdk::jni::android::app::ActivityManager::getMemoryInfo(MemoryInfo & memoryInfo)
```

Передаёт управление CallOVMethod с аргументами "getMemoryInfo", "android/app/ActivityManager$MemoryInfo", memoryInfo. Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
623 Вызывает CallOVMethod("getMemoryInfo", "android/app/ActivityManager$MemoryInfo", memoryInfo)
```

<a id="sym-1820219"></a>

## gamesdk::jni::android::app::ActivityManager::getMemoryClass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 626 · function

```
int32_t gamesdk::jni::android::app::ActivityManager::getMemoryClass()
```

Возвращает результат CallVIMethod с аргументами "getMemoryClass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–626

```
626 Возвращает CallVIMethod("getMemoryClass")
```

<a id="sym-1820220"></a>

## gamesdk::jni::android::app::ActivityManager::getLargeMemoryClass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 627 · function

```
int32_t gamesdk::jni::android::app::ActivityManager::getLargeMemoryClass()
```

Возвращает результат CallVIMethod с аргументами "getLargeMemoryClass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–629

```
628 Возвращает CallVIMethod("getLargeMemoryClass")
```

<a id="sym-1820221"></a>

## gamesdk::jni::android::app::ActivityManager::isLowRamDevice

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 630 · function

```
bool gamesdk::jni::android::app::ActivityManager::isLowRamDevice()
```

Возвращает результат CallVZMethod с аргументами "isLowRamDevice". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает CallVZMethod("isLowRamDevice")
```

<a id="sym-1820222"></a>

## gamesdk::jni::android::app::ActivityManager::getHistoricalProcessExitReasons

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 631 · function

```
java::util::List gamesdk::jni::android::app::ActivityManager::getHistoricalProcessExitReasons(std::string & packageName,int pid,int maxNum)
```

AST · строки 631–636

```
633 Возвращает CallSIIOMethod("getHistoricalProcessExitReasons", packageName.c_str(), pid, maxNum, "java/util/List")
```

<a id="sym-1820223"></a>

## gamesdk::jni::android::app::ApplicationExitInfo::ApplicationExitInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 642 · function

```
gamesdk::jni::android::app::ApplicationExitInfo::ApplicationExitInfo(java::Object && o)
```

AST · строки 642–642

```
642 Инициализирует — : java::Object(std::move(o))
642 Пустое тело функции.
```

<a id="sym-1820224"></a>

## gamesdk::jni::android::app::ApplicationExitInfo::getReason

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 643 · function

```
int gamesdk::jni::android::app::ApplicationExitInfo::getReason()
```

Возвращает результат CallVIMethod с аргументами "getReason". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–643

```
643 Возвращает CallVIMethod("getReason")
```

<a id="sym-1820225"></a>

## gamesdk::jni::AppContext

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jni_wrap.h, строка 651 · prototype

```
android::content::Context gamesdk::jni::AppContext()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820101)

Комментарий исходника

```
A local jni reference to the app context
```

<a id="sym-1820226"></a>

## gamesdk::jni::Ctx::Init

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 31 · function

```
const Ctx * gamesdk::jni::Ctx::Init(JNIEnv * env,jobject ctx)
```

AST · строки 31–35

```
32 Записывает в theCtx значение std::unique_ptr<Ctx>(new Ctx(env, ctx, ConstructorTag{}))
33 Записывает в theEnv значение env
34 Возвращает theCtx.get()
```

<a id="sym-1820227"></a>

## gamesdk::jni::Ctx::Instance

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 37 · function

```
const Ctx * gamesdk::jni::Ctx::Instance()
```

AST · строки 37–42

```
38 Если (theCtx.get() == nullptr)
39   Вызывает ALOGE("You must call jni::Ctx::Init before using any jni::Ctx methods")
41 Возвращает theCtx.get()
```

<a id="sym-1820228"></a>

## gamesdk::jni::Ctx::Destroy

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 44 · function

```
void gamesdk::jni::Ctx::Destroy()
```

Передаёт управление theCtx.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает theCtx.reset()
```

<a id="sym-1820229"></a>

## gamesdk::jni::Ctx::Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 46 · function

```
gamesdk::jni::Ctx::Ctx(JNIEnv * env,jobject ctx,ConstructorTag)
```

AST · строки 46–51

```
47 Если (env)
48   Записывает в jctx_ значение env->NewGlobalRef(ctx)
49   Вызывает env->GetJavaVM(&jvm_)
```

<a id="sym-1820230"></a>

## gamesdk::jni::Ctx::~Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 53 · function

```
gamesdk::jni::Ctx::~Ctx()
```

AST · строки 53–60

```
54 Если (jctx_)
55   Объявляет — JNIEnv* env = Env();
56   Если (env)
57     Вызывает env->DeleteGlobalRef(jctx_)
```

<a id="sym-1820231"></a>

## gamesdk::jni::Ctx::Env

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 61 · function

```
JNIEnv * gamesdk::jni::Ctx::Env() const
```

AST · строки 61–66

```
62 Если (theEnv == nullptr && jvm_ != nullptr)
63   Вызывает jvm_->AttachCurrentThread(&theEnv, NULL)
65 Возвращает theEnv
```

<a id="sym-1820232"></a>

## gamesdk::jni::Ctx::DetachThread

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.cpp, строка 68 · function

```
void gamesdk::jni::Ctx::DetachThread() const
```

AST · строки 68–71

```
69 Если (jvm_ != nullptr)
69   Вызывает jvm_->DetachCurrentThread()
70 Записывает в theEnv значение nullptr
```

<a id="sym-1820233"></a>

## gamesdk::jni::Ctx::Init

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 35 · prototype

```
const Ctx * gamesdk::jni::Ctx::Init(JNIEnv * env,jobject ctx)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820226)

<a id="sym-1820234"></a>

## gamesdk::jni::Ctx::Destroy

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 36 · prototype

```
void gamesdk::jni::Ctx::Destroy()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820228)

<a id="sym-1820235"></a>

## gamesdk::jni::Ctx::Instance

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 37 · prototype

```
const Ctx * gamesdk::jni::Ctx::Instance()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820227)

<a id="sym-1820236"></a>

## gamesdk::jni::Ctx::Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 38 · prototype

```
gamesdk::jni::Ctx::Ctx(JNIEnv * env,jobject ctx,ConstructorTag)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820229)

<a id="sym-1820237"></a>

## gamesdk::jni::Ctx::~Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 39 · prototype

```
gamesdk::jni::Ctx::~Ctx()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820230)

<a id="sym-1820238"></a>

## gamesdk::jni::Ctx::Env

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 40 · prototype

```
JNIEnv * gamesdk::jni::Ctx::Env() const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820231)

<a id="sym-1820239"></a>

## gamesdk::jni::Ctx::Jvm

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 41 · function

```
JavaVM * gamesdk::jni::Ctx::Jvm() const
```

AST · строки 41–41

```
41 Возвращает jvm_
```

<a id="sym-1820240"></a>

## gamesdk::jni::Ctx::AppCtx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 42 · function

```
jobject gamesdk::jni::Ctx::AppCtx() const
```

AST · строки 42–42

```
42 Возвращает jctx_
```

<a id="sym-1820241"></a>

## gamesdk::jni::Ctx::IsValid

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 43 · function

```
bool gamesdk::jni::Ctx::IsValid() const
```

AST · строки 43–43

```
43 Возвращает jvm_ != nullptr && jctx_ != nullptr
```

<a id="sym-1820242"></a>

## gamesdk::jni::Ctx::DetachThread

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 44 · prototype

```
void gamesdk::jni::Ctx::DetachThread() const
```

[Разбор связанной реализации](symbols-1821.md#sym-1820232)

<a id="sym-1820243"></a>

## gamesdk::jni::Ctx::Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 45 · prototype

```
gamesdk::jni::Ctx::Ctx()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1820244"></a>

## gamesdk::jni::Ctx::Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 46 · prototype

```
gamesdk::jni::Ctx::Ctx(const Ctx &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1820245"></a>

## gamesdk::jni::Ctx::Ctx

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 47 · prototype

```
gamesdk::jni::Ctx::Ctx(Ctx &&)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1820246"></a>

## gamesdk::jni::Ctx::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/jni/jnictx.h, строка 48 · prototype

```
Ctx & gamesdk::jni::Ctx::operator =(const Ctx & rhs)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1820247"></a>

## gamesdk::getSystemPropViaCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.cpp, строка 26 · function

```
std::string gamesdk::getSystemPropViaCallback(const char * key,const char * default_value="")
```

AST · строки 26–42

```
28 Объявляет — const prop_info* prop = __system_property_find(key);
29 Если (prop == nullptr)
30   Возвращает default_value
32 Объявляет — std::string return_value;
33 Объявляет — auto thunk = [](void* cookie, const char* /*name*/, const char* value, uint32_t /*serial*/) { if (value != nullptr) { std::string* r = static_cast<std::string*>(cookie); *r = value; } };
40 Вызывает __system_property_read_callback(prop, thunk, &return_value)
41 Возвращает return_value
```

<a id="sym-1820248"></a>

## gamesdk::getSystemPropViaCallback::__anonb358dc270102

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.cpp, строка 34 · function

```
gamesdk::getSystemPropViaCallback::__anonb358dc270102(void* cookie, const char* , const char* value, uint32_t )
```

Лямбда AST · строки 34–39

```
33 Захват лямбды — []
35 Если (value != nullptr)
36   Объявляет — std::string* r = static_cast<std::string*>(cookie);
37   Записывает в *r значение value
```

<a id="sym-1820249"></a>

## gamesdk::GetSystemProp

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.cpp, строка 55 · function

```
std::string gamesdk::GetSystemProp(const char * key,const char * default_value)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if __ANDROID_API__ >= 26
57   Возвращает getSystemPropViaCallback(key, default_value)
58   Ветка препроцессора — #else
59     Возвращает getSystemPropViaGet(key, default_value)
```

<a id="sym-1820250"></a>

## gamesdk::GetSystemPropAsInt

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.cpp, строка 63 · function

```
int gamesdk::GetSystemPropAsInt(const char * key,int default_value)
```

AST · строки 63–66

```
64 Объявляет — std::string prop = GetSystemProp(key);
65 Возвращает prop == "" ? default_value : strtoll(prop.c_str(), nullptr, 10)
```

<a id="sym-1820251"></a>

## gamesdk::GetSystemPropAsBool

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.cpp, строка 68 · function

```
bool gamesdk::GetSystemPropAsBool(const char * key,bool default_value)
```

AST · строки 68–70

```
69 Возвращает GetSystemPropAsInt(key, default_value) != 0
```

<a id="sym-1820252"></a>

## gamesdk::GetSystemProp

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.h, строка 24 · prototype

```
std::string gamesdk::GetSystemProp(const char * key,const char * default_value="")
```

[Разбор связанной реализации](symbols-1821.md#sym-1820249)

Комментарий исходника

```
Get the value of the given system property
```

<a id="sym-1820253"></a>

## gamesdk::GetSystemPropAsInt

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.h, строка 27 · prototype

```
int gamesdk::GetSystemPropAsInt(const char * key,int default_value=0)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820250)

Комментарий исходника

```
Get the value of the given system property as an integer
```

<a id="sym-1820254"></a>

## gamesdk::GetSystemPropAsBool

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/system_utils.h, строка 30 · prototype

```
bool gamesdk::GetSystemPropAsBool(const char * key,bool default_value=false)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820251)

Комментарий исходника

```
Get the value of the given system property as a bool
```

<a id="sym-1820255"></a>

## oboe::AudioStream::AudioStream

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 49 · function

```
oboe::AudioStream::AudioStream()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1820256"></a>

## oboe::AudioStream::AudioStream

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 56 · prototype

```
oboe::AudioStream::AudioStream(const AudioStreamBuilder & builder)
```

Комментарий исходника

```
Construct an `AudioStream` using the given `AudioStreamBuilder`

@param builder containing all the stream's attributes
```

<a id="sym-1820257"></a>

## oboe::AudioStream::~AudioStream

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 58 · prototype

```
oboe::AudioStream::~AudioStream()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1820258"></a>

## oboe::AudioStream::open

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 68 · prototype

```
Result oboe::AudioStream::open()
```

Комментарий исходника

```
Open a stream based on the current settings.

Note that we do not recommend re-opening a stream that has been closed.
TODO Should we prevent re-opening?

@return
```

<a id="sym-1820259"></a>

## oboe::AudioStream::close

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 73 · prototype

```
Result oboe::AudioStream::close()
```

Комментарий исходника

```
Close the stream and deallocate any resources from the open() call.
```

<a id="sym-1820260"></a>

## oboe::AudioStream::start

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 79 · prototype

```
Result oboe::AudioStream::start(int64_t timeoutNanoseconds=kDefaultTimeoutNanos)
```

Комментарий исходника

```
Start the stream. This will block until the stream has been started, an error occurs
or `timeoutNanoseconds` has been reached.
```

<a id="sym-1820261"></a>

## oboe::AudioStream::pause

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 85 · prototype

```
Result oboe::AudioStream::pause(int64_t timeoutNanoseconds=kDefaultTimeoutNanos)
```

Комментарий исходника

```
Pause the stream. This will block until the stream has been paused, an error occurs
or `timeoutNanoseconds` has been reached.
```

<a id="sym-1820262"></a>

## oboe::AudioStream::flush

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 91 · prototype

```
Result oboe::AudioStream::flush(int64_t timeoutNanoseconds=kDefaultTimeoutNanos)
```

Комментарий исходника

```
Flush the stream. This will block until the stream has been flushed, an error occurs
or `timeoutNanoseconds` has been reached.
```

<a id="sym-1820263"></a>

## oboe::AudioStream::stop

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 97 · prototype

```
Result oboe::AudioStream::stop(int64_t timeoutNanoseconds=kDefaultTimeoutNanos)
```

Комментарий исходника

```
Stop the stream. This will block until the stream has been stopped, an error occurs
or `timeoutNanoseconds` has been reached.
```

<a id="sym-1820264"></a>

## oboe::AudioStream::requestStart

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 107 · prototype

```
Result oboe::AudioStream::requestStart()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820265"></a>

## oboe::AudioStream::requestPause

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 113 · prototype

```
Result oboe::AudioStream::requestPause()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820266"></a>

## oboe::AudioStream::requestFlush

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 119 · prototype

```
Result oboe::AudioStream::requestFlush()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820267"></a>

## oboe::AudioStream::requestStop

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 125 · prototype

```
Result oboe::AudioStream::requestStop()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820268"></a>

## oboe::AudioStream::getState

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 132 · prototype

```
StreamState oboe::AudioStream::getState()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820269"></a>

## oboe::AudioStream::waitForStateChange

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 161 · prototype

```
Result oboe::AudioStream::waitForStateChange(StreamState inputState,StreamState * nextState,int64_t timeoutNanoseconds)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820270"></a>

## oboe::AudioStream::setBufferSizeInFrames

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 177 · function

```
ResultWithValue<int32_t> oboe::AudioStream::setBufferSizeInFrames(int32_t requestedFrames)
```

AST · строки 177–179

```
178 Возвращает Result::ErrorUnimplemented
```

<a id="sym-1820271"></a>

## oboe::AudioStream::getXRunCount

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 193 · function

```
ResultWithValue<int32_t> oboe::AudioStream::getXRunCount() const
```

AST · строки 193–195

```
194 Возвращает ResultWithValue<int32_t>(Result::ErrorUnimplemented)
```

<a id="sym-1820272"></a>

## oboe::AudioStream::isXRunCountSupported

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 200 · prototype

```
bool oboe::AudioStream::isXRunCountSupported() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820273"></a>

## oboe::AudioStream::getFramesPerBurst

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 207 · prototype

```
int32_t oboe::AudioStream::getFramesPerBurst()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820274"></a>

## oboe::AudioStream::getBytesPerFrame

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 216 · function

```
int32_t oboe::AudioStream::getBytesPerFrame() const
```

AST · строки 216–216

```
216 Возвращает mChannelCount * getBytesPerSample()
```

<a id="sym-1820275"></a>

## oboe::AudioStream::getBytesPerSample

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 224 · prototype

```
int32_t oboe::AudioStream::getBytesPerSample() const
```

Комментарий исходника

```
Get the number of bytes per sample. This is calculated using the sample format. For example,
a stream using 16-bit integer samples will have 2 bytes per sample.

@return the number of bytes per sample.
```

<a id="sym-1820276"></a>

## oboe::AudioStream::getFramesWritten

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 232 · prototype

```
int64_t oboe::AudioStream::getFramesWritten()
```

Комментарий исходника

```
The number of audio frames written into the stream.
This monotonic counter will never get reset.

@return the number of frames written so far
```

<a id="sym-1820277"></a>

## oboe::AudioStream::getFramesRead

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 240 · prototype

```
int64_t oboe::AudioStream::getFramesRead()
```

Комментарий исходника

```
The number of audio frames read from the stream.
This monotonic counter will never get reset.

@return the number of frames read so far
```

<a id="sym-1820278"></a>

## oboe::AudioStream::calculateLatencyMillis

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 265 · function

```
ResultWithValue<double> oboe::AudioStream::calculateLatencyMillis()
```

AST · строки 265–267

```
266 Возвращает ResultWithValue<double>(Result::ErrorUnimplemented)
```

<a id="sym-1820279"></a>

## oboe::AudioStream::getTimestamp

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 284 · function

```
Result oboe::AudioStream::getTimestamp(clockid_t clockId,int64_t * framePosition,int64_t * timeNanoseconds)
```

AST · строки 284–288

```
287 Возвращает Result::ErrorUnimplemented
```

<a id="sym-1820280"></a>

## oboe::AudioStream::getTimestamp

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 305 · function

```
ResultWithValue<FrameTimestamp> oboe::AudioStream::getTimestamp(clockid_t clockId)
```

AST · строки 305–307

```
306 Возвращает Result::ErrorUnimplemented
```

<a id="sym-1820281"></a>

## oboe::AudioStream::write

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 322 · function

```
ResultWithValue<int32_t> oboe::AudioStream::write(const void * buffer,int32_t numFrames,int64_t timeoutNanoseconds)
```

AST · строки 322–326

```
325 Возвращает ResultWithValue<int32_t>(Result::ErrorUnimplemented)
```

<a id="sym-1820282"></a>

## oboe::AudioStream::read

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 340 · function

```
ResultWithValue<int32_t> oboe::AudioStream::read(void * buffer,int32_t numFrames,int64_t timeoutNanoseconds)
```

AST · строки 340–344

```
343 Возвращает ResultWithValue<int32_t>(Result::ErrorUnimplemented)
```

<a id="sym-1820283"></a>

## oboe::AudioStream::getAudioApi

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 351 · prototype

```
AudioApi oboe::AudioStream::getAudioApi() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820284"></a>

## oboe::AudioStream::usesAAudio

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 358 · function

```
bool oboe::AudioStream::usesAAudio() const
```

AST · строки 358–360

```
359 Возвращает getAudioApi() == AudioApi::AAudio
```

<a id="sym-1820285"></a>

## oboe::AudioStream::getUnderlyingStream

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 370 · function

```
void * oboe::AudioStream::getUnderlyingStream() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 370–372

```
371 Возвращает nullptr
```

<a id="sym-1820286"></a>

## oboe::AudioStream::launchStopThread

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 377 · prototype

```
void oboe::AudioStream::launchStopThread()
```

Комментарий исходника

```
Launch a thread that will stop the stream.
```

<a id="sym-1820287"></a>

## oboe::AudioStream::waitForStateTransition

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 387 · prototype

```
Result oboe::AudioStream::waitForStateTransition(StreamState startingState,StreamState endingState,int64_t timeoutNanoseconds)
```

Комментарий исходника

```
Wait for a transition from one state to another.
@return OK if the endingState was observed, or ErrorUnexpectedState
  if any state that was not the startingState or endingState was observed
  or ErrorTimeout.
```

<a id="sym-1820288"></a>

## oboe::AudioStream::onDefaultCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 398 · function

```
DataCallbackResult oboe::AudioStream::onDefaultCallback(void * audioData,int numFrames)
```

AST · строки 398–400

```
399 Возвращает DataCallbackResult::Stop
```

<a id="sym-1820289"></a>

## oboe::AudioStream::fireDataCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 410 · prototype

```
DataCallbackResult oboe::AudioStream::fireDataCallback(void * audioData,int numFrames)
```

Комментарий исходника

```
Override this to provide your own behaviour for the audio callback

@param audioData container array which audio frames will be written into or read from
@param numFrames number of frames which were read/written
@return the result of the callback: stop or continue
```

<a id="sym-1820290"></a>

## oboe::AudioStream::updateFramesWritten

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 415 · prototype

```
void oboe::AudioStream::updateFramesWritten()
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820291"></a>

## oboe::AudioStream::updateFramesRead

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 420 · prototype

```
void oboe::AudioStream::updateFramesRead()
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820292"></a>

## oboe::AudioStream::isDataCallbackEnabled

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 425 · function

```
bool oboe::AudioStream::isDataCallbackEnabled()
```

AST · строки 425–427

```
426 Возвращает mDataCallbackEnabled
```

<a id="sym-1820293"></a>

## oboe::AudioStream::setDataCallbackEnabled

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStream.h, строка 433 · function

```
void oboe::AudioStream::setDataCallbackEnabled(bool enabled)
```

Выполняет присваивание mDataCallbackEnabled из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–435

```
434 Записывает в mDataCallbackEnabled значение enabled
```

<a id="sym-1820294"></a>

## oboe::AudioStreamBase::AudioStreamBase

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 32 · function

```
oboe::AudioStreamBase::AudioStreamBase()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1820295"></a>

## oboe::AudioStreamBase::~AudioStreamBase

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 34 · prototype

```
oboe::AudioStreamBase::~AudioStreamBase()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1820296"></a>

## oboe::AudioStreamBase::AudioStreamBase

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 41 · prototype

```
oboe::AudioStreamBase::AudioStreamBase(const AudioStreamBase &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1820297"></a>

## oboe::AudioStreamBase::operator =

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 46 · prototype

```
AudioStreamBase & oboe::AudioStreamBase::operator =(const AudioStreamBase &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1820298"></a>

## oboe::AudioStreamBase::getChannelCount

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 51 · function

```
int32_t oboe::AudioStreamBase::getChannelCount() const
```

AST · строки 51–51

```
51 Возвращает mChannelCount
```

<a id="sym-1820299"></a>

## oboe::AudioStreamBase::getDirection

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 56 · function

```
Direction oboe::AudioStreamBase::getDirection() const
```

AST · строки 56–56

```
56 Возвращает mDirection
```

<a id="sym-1820300"></a>

## oboe::AudioStreamBase::getSampleRate

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 61 · function

```
int32_t oboe::AudioStreamBase::getSampleRate() const
```

AST · строки 61–61

```
61 Возвращает mSampleRate
```

<a id="sym-1820301"></a>

## oboe::AudioStreamBase::getFramesPerCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 66 · function

```
int32_t oboe::AudioStreamBase::getFramesPerCallback() const
```

AST · строки 66–66

```
66 Возвращает mFramesPerCallback
```

<a id="sym-1820302"></a>

## oboe::AudioStreamBase::getFormat

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 71 · function

```
AudioFormat oboe::AudioStreamBase::getFormat() const
```

AST · строки 71–71

```
71 Возвращает mFormat
```

<a id="sym-1820303"></a>

## oboe::AudioStreamBase::getBufferSizeInFrames

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 79 · function

```
int32_t oboe::AudioStreamBase::getBufferSizeInFrames()
```

AST · строки 79–79

```
79 Возвращает mBufferSizeInFrames
```

<a id="sym-1820304"></a>

## oboe::AudioStreamBase::getBufferCapacityInFrames

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 84 · function

```
int32_t oboe::AudioStreamBase::getBufferCapacityInFrames() const
```

AST · строки 84–84

```
84 Возвращает mBufferCapacityInFrames
```

<a id="sym-1820305"></a>

## oboe::AudioStreamBase::getSharingMode

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 89 · function

```
SharingMode oboe::AudioStreamBase::getSharingMode() const
```

AST · строки 89–89

```
89 Возвращает mSharingMode
```

<a id="sym-1820306"></a>

## oboe::AudioStreamBase::getPerformanceMode

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 94 · function

```
PerformanceMode oboe::AudioStreamBase::getPerformanceMode() const
```

AST · строки 94–94

```
94 Возвращает mPerformanceMode
```

<a id="sym-1820307"></a>

## oboe::AudioStreamBase::getDeviceId

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 99 · function

```
int32_t oboe::AudioStreamBase::getDeviceId() const
```

AST · строки 99–99

```
99 Возвращает mDeviceId
```

<a id="sym-1820308"></a>

## oboe::AudioStreamBase::getCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 104 · function

```
AudioStreamCallback * oboe::AudioStreamBase::getCallback() const
```

AST · строки 104–106

```
105 Возвращает mStreamCallback
```

<a id="sym-1820309"></a>

## oboe::AudioStreamBase::getUsage

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 111 · function

```
Usage oboe::AudioStreamBase::getUsage() const
```

AST · строки 111–111

```
111 Возвращает mUsage
```

<a id="sym-1820310"></a>

## oboe::AudioStreamBase::getContentType

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 116 · function

```
ContentType oboe::AudioStreamBase::getContentType() const
```

AST · строки 116–116

```
116 Возвращает mContentType
```

<a id="sym-1820311"></a>

## oboe::AudioStreamBase::getInputPreset

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 121 · function

```
InputPreset oboe::AudioStreamBase::getInputPreset() const
```

AST · строки 121–121

```
121 Возвращает mInputPreset
```

<a id="sym-1820312"></a>

## oboe::AudioStreamBase::getSessionId

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBase.h, строка 126 · function

```
SessionId oboe::AudioStreamBase::getSessionId() const
```

AST · строки 126–126

```
126 Возвращает mSessionId
```

<a id="sym-1820313"></a>

## oboe::AudioStreamBuilder::AudioStreamBuilder

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 33 · function

```
oboe::AudioStreamBuilder::AudioStreamBuilder()
```

AST · строки 33–33

```
33 Инициализирует — : AudioStreamBase()
33 Пустое тело функции.
```

<a id="sym-1820314"></a>

## oboe::AudioStreamBuilder::setChannelCount

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 41 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setChannelCount(int channelCount)
```

AST · строки 41–44

```
42 Записывает в mChannelCount значение channelCount
43 Возвращает this
```

<a id="sym-1820315"></a>

## oboe::AudioStreamBuilder::setDirection

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 51 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setDirection(Direction direction)
```

AST · строки 51–54

```
52 Записывает в mDirection значение direction
53 Возвращает this
```

<a id="sym-1820316"></a>

## oboe::AudioStreamBuilder::setSampleRate

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 67 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setSampleRate(int32_t sampleRate)
```

AST · строки 67–70

```
68 Записывает в mSampleRate значение sampleRate
69 Возвращает this
```

<a id="sym-1820317"></a>

## oboe::AudioStreamBuilder::setFramesPerCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 86 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setFramesPerCallback(int framesPerCallback)
```

AST · строки 86–89

```
87 Записывает в mFramesPerCallback значение framesPerCallback
88 Возвращает this
```

<a id="sym-1820318"></a>

## oboe::AudioStreamBuilder::setFormat

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 97 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setFormat(AudioFormat format)
```

AST · строки 97–100

```
98 Записывает в mFormat значение format
99 Возвращает this
```

<a id="sym-1820319"></a>

## oboe::AudioStreamBuilder::setBufferCapacityInFrames

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 114 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setBufferCapacityInFrames(int32_t bufferCapacityInFrames)
```

AST · строки 114–117

```
115 Записывает в mBufferCapacityInFrames значение bufferCapacityInFrames
116 Возвращает this
```

<a id="sym-1820320"></a>

## oboe::AudioStreamBuilder::getAudioApi

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 129 · function

```
AudioApi oboe::AudioStreamBuilder::getAudioApi() const
```

AST · строки 129–129

```
129 Возвращает mAudioApi
```

<a id="sym-1820321"></a>

## oboe::AudioStreamBuilder::setAudioApi

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 140 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setAudioApi(AudioApi audioApi)
```

AST · строки 140–143

```
141 Записывает в mAudioApi значение audioApi
142 Возвращает this
```

<a id="sym-1820322"></a>

## oboe::AudioStreamBuilder::isAAudioSupported

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 152 · prototype

```
bool oboe::AudioStreamBuilder::isAAudioSupported()
```

Комментарий исходника

```
Is the AAudio API supported on this device?

AAudio was introduced in the Oreo 8.0 release.

@return true if supported
```

<a id="sym-1820323"></a>

## oboe::AudioStreamBuilder::isAAudioRecommended

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 162 · prototype

```
bool oboe::AudioStreamBuilder::isAAudioRecommended()
```

Комментарий исходника

```
Is the AAudio API recommended this device?

AAudio may be supported but not recommended because of version specific issues.
AAudio is not recommended for Android 8.0 or earlier versions.

@return true if recommended
```

<a id="sym-1820324"></a>

## oboe::AudioStreamBuilder::setSharingMode

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 172 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setSharingMode(SharingMode sharingMode)
```

AST · строки 172–175

```
173 Записывает в mSharingMode значение sharingMode
174 Возвращает this
```

<a id="sym-1820325"></a>

## oboe::AudioStreamBuilder::setPerformanceMode

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 185 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setPerformanceMode(PerformanceMode performanceMode)
```

AST · строки 185–188

```
186 Записывает в mPerformanceMode значение performanceMode
187 Возвращает this
```

<a id="sym-1820326"></a>

## oboe::AudioStreamBuilder::setUsage

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 203 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setUsage(Usage usage)
```

AST · строки 203–206

```
204 Записывает в mUsage значение usage
205 Возвращает this
```

<a id="sym-1820327"></a>

## oboe::AudioStreamBuilder::setContentType

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 220 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setContentType(ContentType contentType)
```

AST · строки 220–223

```
221 Записывает в mContentType значение contentType
222 Возвращает this
```

<a id="sym-1820328"></a>

## oboe::AudioStreamBuilder::setInputPreset

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 240 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setInputPreset(InputPreset inputPreset)
```

AST · строки 240–243

```
241 Записывает в mInputPreset значение inputPreset
242 Возвращает this
```

<a id="sym-1820329"></a>

## oboe::AudioStreamBuilder::setSessionId

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 269 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setSessionId(SessionId sessionId)
```

AST · строки 269–272

```
270 Записывает в mSessionId значение sessionId
271 Возвращает this
```

<a id="sym-1820330"></a>

## oboe::AudioStreamBuilder::setDeviceId

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 286 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setDeviceId(int32_t deviceId)
```

AST · строки 286–289

```
287 Записывает в mDeviceId значение deviceId
288 Возвращает this
```

<a id="sym-1820331"></a>

## oboe::AudioStreamBuilder::setCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 312 · function

```
AudioStreamBuilder * oboe::AudioStreamBuilder::setCallback(AudioStreamCallback * streamCallback)
```

AST · строки 312–315

```
313 Записывает в mStreamCallback значение streamCallback
314 Возвращает this
```

<a id="sym-1820332"></a>

## oboe::AudioStreamBuilder::openStream

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 325 · prototype

```
Result oboe::AudioStreamBuilder::openStream(AudioStream ** stream)
```

Комментарий исходника

```
Create and open a stream object based on the current settings.

The caller owns the pointer to the AudioStream object.

@param stream pointer to a variable to receive the stream address
@return OBOE_OK if successful or a negative error code
```

<a id="sym-1820333"></a>

## oboe::AudioStreamBuilder::build

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamBuilder.h, строка 338 · prototype

```
oboe::AudioStream * oboe::AudioStreamBuilder::build()
```

Комментарий исходника

```
Create an AudioStream object. The AudioStream must be opened before use.

The caller owns the pointer.

@return pointer to an AudioStream object or nullptr.
```

<a id="sym-1820334"></a>

## oboe::AudioStreamCallback::~AudioStreamCallback

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamCallback.h, строка 35 · prototype

```
oboe::AudioStreamCallback::~AudioStreamCallback()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1820335"></a>

## oboe::AudioStreamCallback::onAudioReady

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamCallback.h, строка 83 · prototype

```
DataCallbackResult oboe::AudioStreamCallback::onAudioReady(AudioStream * oboeStream,void * audioData,int32_t numFrames)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820336"></a>

## oboe::AudioStreamCallback::onErrorBeforeClose

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamCallback.h, строка 100 · function

```
void oboe::AudioStreamCallback::onErrorBeforeClose(AudioStream * oboeStream,Result error)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1820337"></a>

## oboe::AudioStreamCallback::onErrorAfterClose

Source/ThirdParty/GoogleOboe/Public/oboe/AudioStreamCallback.h, строка 112 · function

```
void oboe::AudioStreamCallback::onErrorAfterClose(AudioStream * oboeStream,Result error)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1820338"></a>

## oboe::LatencyTuner::LatencyTuner

Source/ThirdParty/GoogleOboe/Public/oboe/LatencyTuner.h, строка 49 · prototype

```
oboe::LatencyTuner::LatencyTuner(AudioStream & stream)
```

Комментарий исходника

```
Construct a new LatencyTuner object which will act on the given audio stream

@param stream the stream who's latency will be tuned
```

<a id="sym-1820339"></a>

## oboe::LatencyTuner::LatencyTuner

Source/ThirdParty/GoogleOboe/Public/oboe/LatencyTuner.h, строка 57 · prototype

```
oboe::LatencyTuner::LatencyTuner(AudioStream & stream,int32_t maximumBufferSize)
```

Комментарий исходника

```
Construct a new LatencyTuner object which will act on the given audio stream.

@param stream the stream who's latency will be tuned
@param the maximum buffer size which the tune() operation will set the buffer size to
```

<a id="sym-1820340"></a>

## oboe::LatencyTuner::tune

Source/ThirdParty/GoogleOboe/Public/oboe/LatencyTuner.h, строка 67 · prototype

```
Result oboe::LatencyTuner::tune()
```

Комментарий исходника

```
Adjust the bufferSizeInFrames to optimize latency.
It will start with a low latency and then raise it if an underrun occurs.

Latency tuning is only supported for AAudio.

@return OK or negative error, ErrorUnimplemented for OpenSL ES
```

<a id="sym-1820341"></a>

## oboe::LatencyTuner::requestReset

Source/ThirdParty/GoogleOboe/Public/oboe/LatencyTuner.h, строка 77 · prototype

```
void oboe::LatencyTuner::requestReset()
```

Комментарий исходника

```
This may be called from another thread. Then tune() will call reset(),
which will lower the latency to the minimum and then allow it to rise back up
if there are glitches.

This is typically called in response to a user decision to minimize latency. In other words,
call this from a button handler.
```

<a id="sym-1820342"></a>

## oboe::LatencyTuner::isAtMaximumBufferSize

Source/ThirdParty/GoogleOboe/Public/oboe/LatencyTuner.h, строка 84 · prototype

```
bool oboe::LatencyTuner::isAtMaximumBufferSize()
```

Комментарий исходника

```
@return true if the audio stream's buffer size is at the maximum value. If no maximum value
was specified when constructing the LatencyTuner then the value of
stream->getBufferCapacityInFrames is used
```

<a id="sym-1820343"></a>

## oboe::LatencyTuner::reset

Source/ThirdParty/GoogleOboe/Public/oboe/LatencyTuner.h, строка 95 · prototype

```
void oboe::LatencyTuner::reset()
```

Комментарий исходника

```
Drop the latency down to the minimum and then let it rise back up.
This is useful if a glitch caused the latency to increase and it hasn't gone back down.

This should only be called in the same thread as tune().
```

<a id="sym-1820344"></a>

## oboe::ResultWithValue::ResultWithValue

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 55 · function

```
oboe::ResultWithValue::ResultWithValue(oboe::Result error)
```

AST · строки 55–57

```
56 Инициализирует — : mValue{} , mError(error)
57 Пустое тело функции.
```

<a id="sym-1820345"></a>

## oboe::ResultWithValue::ResultWithValue

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 64 · function

```
oboe::ResultWithValue::ResultWithValue(T value)
```

AST · строки 64–66

```
65 Инициализирует — : mValue(value) , mError(oboe::Result::OK)
66 Пустое тело функции.
```

<a id="sym-1820346"></a>

## oboe::ResultWithValue::error

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 73 · function

```
oboe::Result oboe::ResultWithValue::error() const
```

AST · строки 73–75

```
74 Возвращает mError
```

<a id="sym-1820347"></a>

## oboe::ResultWithValue::value

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 81 · function

```
T oboe::ResultWithValue::value() const
```

AST · строки 81–83

```
82 Возвращает mValue
```

<a id="sym-1820348"></a>

## oboe::ResultWithValue::operator bool

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 88 · function

```
oboe::ResultWithValue::operator bool() const
```

Результат определяет оператор == для левого операнда mError и правого операнда oboe::Result::OK.

Границы Ctags · строки 88–88

```
88 Возвращает mError == oboe::Result::OK
```

<a id="sym-1820349"></a>

## oboe::ResultWithValue::operator !

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 100 · function

```
bool oboe::ResultWithValue::operator !() const
```

Результат определяет оператор != для левого операнда mError и правого операнда oboe::Result::OK.

AST · строки 100–100

```
100 Возвращает mError != oboe::Result::OK
```

<a id="sym-1820350"></a>

## oboe::ResultWithValue::operator Result

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 110 · function

```
oboe::ResultWithValue::operator Result() const
```

Границы Ctags · строки 110–112

```
111 Возвращает mError
```

<a id="sym-1820351"></a>

## oboe::ResultWithValue::createBasedOnSign

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 121 · function

```
ResultWithValue<T> oboe::ResultWithValue::createBasedOnSign(T numericResult)
```

AST · строки 121–132

```
124 Операция — static_assert(std::is_arithmetic<T>::value, "createBasedOnSign can only be called for numeric types (int or float)");
127 Если (numericResult >= 0)
128   Возвращает ResultWithValue<T>(numericResult)
129 Иначе
130   Возвращает ResultWithValue<T>(static_cast<Result>(numericResult))
```

<a id="sym-1820352"></a>

## oboe::operator <<

Source/ThirdParty/GoogleOboe/Public/oboe/ResultWithValue.h, строка 143 · function

```
std::ostream & oboe::operator <<(std::ostream & strm,const ResultWithValue<T> & result)
```

Границы Ctags · строки 143–150

```
144 Если (!result)
145   Операция — strm << convertToText(result.error())
146 Иначе
147   Операция — strm << result.value()
149 Возвращает strm
```

<a id="sym-1820353"></a>

## oboe::StabilizedCallback::StabilizedCallback

Source/ThirdParty/GoogleOboe/Public/oboe/StabilizedCallback.h, строка 28 · prototype

```
oboe::StabilizedCallback::StabilizedCallback(AudioStreamCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1820354"></a>

## oboe::StabilizedCallback::onAudioReady

Source/ThirdParty/GoogleOboe/Public/oboe/StabilizedCallback.h, строка 31 · prototype

```
DataCallbackResult oboe::StabilizedCallback::onAudioReady(AudioStream * oboeStream,void * audioData,int32_t numFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1820355"></a>

## oboe::StabilizedCallback::onErrorBeforeClose

Source/ThirdParty/GoogleOboe/Public/oboe/StabilizedCallback.h, строка 33 · function

```
void oboe::StabilizedCallback::onErrorBeforeClose(AudioStream * oboeStream,Result error)
```

Возвращает результат mCallback->onErrorBeforeClose с аргументами oboeStream, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает mCallback->onErrorBeforeClose(oboeStream, error)
```

<a id="sym-1820356"></a>

## oboe::StabilizedCallback::onErrorAfterClose

Source/ThirdParty/GoogleOboe/Public/oboe/StabilizedCallback.h, строка 37 · function

```
void oboe::StabilizedCallback::onErrorAfterClose(AudioStream * oboeStream,Result error)
```

AST · строки 37–44

```
40 Записывает в mFrameCount значение 0
41 Записывает в mEpochTimeNanos значение 0
42 Записывает в mOpsPerNano значение 1
43 Возвращает mCallback->onErrorAfterClose(oboeStream, error)
```

<a id="sym-1820357"></a>

## oboe::StabilizedCallback::generateLoad

Source/ThirdParty/GoogleOboe/Public/oboe/StabilizedCallback.h, строка 53 · prototype

```
void oboe::StabilizedCallback::generateLoad(int64_t durationNanos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1820358"></a>

## oboe::convertFloatToPcm16

Source/ThirdParty/GoogleOboe/Public/oboe/Utilities.h, строка 33 · prototype

```
void oboe::convertFloatToPcm16(const float * source,int16_t * destination,int32_t numSamples)
```

Комментарий исходника

```
Convert an array of floats to an array of 16-bit integers.

@param source the input array.
@param destination the output array.
@param numSamples the number of values to convert.
```

<a id="sym-1820359"></a>

## oboe::convertPcm16ToFloat

Source/ThirdParty/GoogleOboe/Public/oboe/Utilities.h, строка 42 · prototype

```
void oboe::convertPcm16ToFloat(const int16_t * source,float * destination,int32_t numSamples)
```

Комментарий исходника

```
Convert an array of 16-bit integers to an array of floats.

@param source the input array.
@param destination the output array.
@param numSamples the number of values to convert.
```

<a id="sym-1820360"></a>

## oboe::convertFormatToSizeInBytes

Source/ThirdParty/GoogleOboe/Public/oboe/Utilities.h, строка 47 · prototype

```
int32_t oboe::convertFormatToSizeInBytes(AudioFormat format)
```

Комментарий исходника

```
@return the size of a sample of the given format in bytes or 0 if format is invalid
```

<a id="sym-1820361"></a>

## oboe::convertToText

Source/ThirdParty/GoogleOboe/Public/oboe/Utilities.h, строка 59 · prototype

```
const char * oboe::convertToText(FromType input)
```

Комментарий исходника

```
The text is the ASCII symbol corresponding to the supplied Oboe enum value,
or an English message saying the value is unrecognized.
This is intended for developers to use when debugging.
It is not for displaying to users.

@param input object to convert from. @see common/Utilities.cpp for concrete implementations
@return text representation of an Oboe enum value. There is no need to call free on this.
```

<a id="sym-1820362"></a>

## oboe::getSdkVersion

Source/ThirdParty/GoogleOboe/Public/oboe/Utilities.h, строка 69 · prototype

```
int oboe::getSdkVersion()
```

Комментарий исходника

```
Return the version of the SDK that is currently running.

For example, on Android, this would return 27 for Oreo 8.1.
If the version number cannot be determined then this will return -1.

@return version number or -1
```

<a id="sym-1820363"></a>

## oboe::getVersionText

Source/ThirdParty/GoogleOboe/Public/oboe/Version.h, строка 56 · prototype

```
const char * oboe::getVersionText()
```

Реализация для этой записи пока не установлена.

<a id="sym-1820364"></a>

## testing::internal::BuiltInDefaultValueGetter::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 79 · function

```
T testing::internal::BuiltInDefaultValueGetter::Get()
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает T()
```

<a id="sym-1820365"></a>

## testing::internal::BuiltInDefaultValueGetter::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 83 · function

```
T testing::internal::BuiltInDefaultValueGetter::Get()
```

AST · строки 83–89

```
84 Вызывает Assert(false, __FILE__, __LINE__, "Default action undefined for the function return type.")
86 Возвращает internal::Invalid<T>()
```

<a id="sym-1820366"></a>

## testing::internal::BuiltInDefaultValue::Exists

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 104 · function

```
bool testing::internal::BuiltInDefaultValue::Exists()
```

AST · строки 104–106

```
105 Возвращает ::std::is_default_constructible<T>::value
```

<a id="sym-1820367"></a>

## testing::internal::BuiltInDefaultValue::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 108 · function

```
T testing::internal::BuiltInDefaultValue::Get()
```

AST · строки 108–111

```
109 Возвращает BuiltInDefaultValueGetter< T, ::std::is_default_constructible<T>::value>::Get()
```

<a id="sym-1820368"></a>

## testing::internal::BuiltInDefaultValue::Exists

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 119 · function

```
bool testing::internal::BuiltInDefaultValue::Exists()
```

AST · строки 119–119

```
119 Возвращает BuiltInDefaultValue<T>::Exists()
```

<a id="sym-1820369"></a>

## testing::internal::BuiltInDefaultValue::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 120 · function

```
T testing::internal::BuiltInDefaultValue::Get()
```

AST · строки 120–120

```
120 Возвращает BuiltInDefaultValue<T>::Get()
```

<a id="sym-1820370"></a>

## testing::internal::BuiltInDefaultValue::Exists

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 128 · function

```
bool testing::internal::BuiltInDefaultValue::Exists()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-1820371"></a>

## testing::internal::BuiltInDefaultValue::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 129 · function

```
T * testing::internal::BuiltInDefaultValue::Get()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 129–129

```
129 Возвращает nullptr
```

<a id="sym-1820372"></a>

## testing::internal::GMOCK_DEFINE_DEFAULT_ACTION_FOR_RETURN_TYPE_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 144 · prototype

```
testing::internal::GMOCK_DEFINE_DEFAULT_ACTION_FOR_RETURN_TYPE_(bool,false)
```

[Одноимённые определения макроса](macros.md#macro-595)

<a id="sym-1820373"></a>

## testing::DefaultValue::Set

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 192 · function

```
void testing::DefaultValue::Set(T x)
```

AST · строки 192–195

```
193 Операция — delete producer_
194 Записывает в producer_ значение new FixedValueProducer(x)
```

<a id="sym-1820374"></a>

## testing::DefaultValue::SetFactory

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 201 · function

```
void testing::DefaultValue::SetFactory(FactoryFunction factory)
```

AST · строки 201–204

```
202 Операция — delete producer_
203 Записывает в producer_ значение new FactoryValueProducer(factory)
```

<a id="sym-1820375"></a>

## testing::DefaultValue::Clear

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 207 · function

```
void testing::DefaultValue::Clear()
```

AST · строки 207–210

```
208 Операция — delete producer_
209 Записывает в producer_ значение nullptr
```

<a id="sym-1820376"></a>

## testing::DefaultValue::IsSet

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 213 · function

```
bool testing::DefaultValue::IsSet()
```

Результат определяет оператор != для левого операнда producer_ и правого операнда nullptr.

AST · строки 213–213

```
213 Возвращает producer_ != nullptr
```

<a id="sym-1820377"></a>

## testing::DefaultValue::Exists

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 217 · function

```
bool testing::DefaultValue::Exists()
```

AST · строки 217–219

```
218 Возвращает IsSet() || internal::BuiltInDefaultValue<T>::Exists()
```

<a id="sym-1820378"></a>

## testing::DefaultValue::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 224 · function

```
T testing::DefaultValue::Get()
```

AST · строки 224–227

```
225 Возвращает producer_ == nullptr ? internal::BuiltInDefaultValue<T>::Get() : producer_->Produce()
```

<a id="sym-1820379"></a>

## testing::DefaultValue::ValueProducer::~ValueProducer

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 232 · function

```
testing::DefaultValue::ValueProducer::~ValueProducer()
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1820380"></a>

## testing::DefaultValue::ValueProducer::Produce

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 233 · prototype

```
T testing::DefaultValue::ValueProducer::Produce()
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820381"></a>

## testing::DefaultValue::FixedValueProducer::FixedValueProducer

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 238 · function

```
testing::DefaultValue::FixedValueProducer::FixedValueProducer(T value)
```

AST · строки 238–238

```
238 Инициализирует — : value_(value)
238 Пустое тело функции.
```

<a id="sym-1820382"></a>

## testing::DefaultValue::FixedValueProducer::Produce

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 239 · function

```
T testing::DefaultValue::FixedValueProducer::Produce()
```

AST · строки 239–239

```
239 Возвращает value_
```

<a id="sym-1820383"></a>

## testing::DefaultValue::FixedValueProducer::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 243 · prototype

```
testing::DefaultValue::FixedValueProducer::GTEST_DISALLOW_COPY_AND_ASSIGN_(FixedValueProducer)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820384"></a>

## testing::DefaultValue::FactoryValueProducer::FactoryValueProducer

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 248 · function

```
testing::DefaultValue::FactoryValueProducer::FactoryValueProducer(FactoryFunction factory)
```

AST · строки 248–249

```
249 Инициализирует — : factory_(factory)
249 Пустое тело функции.
```

<a id="sym-1820385"></a>

## testing::DefaultValue::FactoryValueProducer::Produce

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 250 · function

```
T testing::DefaultValue::FactoryValueProducer::Produce()
```

Возвращает результат factory_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает factory_()
```

<a id="sym-1820386"></a>

## testing::DefaultValue::FactoryValueProducer::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 254 · prototype

```
testing::DefaultValue::FactoryValueProducer::GTEST_DISALLOW_COPY_AND_ASSIGN_(FactoryValueProducer)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820387"></a>

## testing::DefaultValue::Set

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 266 · function

```
void testing::DefaultValue::Set(T & x)
```

AST · строки 266–268

```
267 Записывает в address_ значение &x
```

<a id="sym-1820388"></a>

## testing::DefaultValue::Clear

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 271 · function

```
void testing::DefaultValue::Clear()
```

Выполняет присваивание address_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–271

```
271 Записывает в address_ значение nullptr
```

<a id="sym-1820389"></a>

## testing::DefaultValue::IsSet

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 274 · function

```
bool testing::DefaultValue::IsSet()
```

Результат определяет оператор != для левого операнда address_ и правого операнда nullptr.

AST · строки 274–274

```
274 Возвращает address_ != nullptr
```

<a id="sym-1820390"></a>

## testing::DefaultValue::Exists

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 278 · function

```
bool testing::DefaultValue::Exists()
```

AST · строки 278–280

```
279 Возвращает IsSet() || internal::BuiltInDefaultValue<T&>::Exists()
```

<a id="sym-1820391"></a>

## testing::DefaultValue::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 285 · function

```
T & testing::DefaultValue::Get()
```

Границы Ctags · строки 285–288

```
286 Возвращает address_ == nullptr ? internal::BuiltInDefaultValue<T&>::Get() : *address_
```

<a id="sym-1820392"></a>

## testing::DefaultValue::Exists

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 299 · function

```
bool testing::DefaultValue::Exists()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 299–299

```
299 Возвращает true
```

<a id="sym-1820393"></a>

## testing::DefaultValue::Get

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 300 · function

```
void testing::DefaultValue::Get()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1820394"></a>

## testing::ActionInterface::ActionInterface

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 318 · function

```
testing::ActionInterface::ActionInterface()
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1820395"></a>

## testing::ActionInterface::~ActionInterface

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 319 · function

```
testing::ActionInterface::~ActionInterface()
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-1820396"></a>

## testing::ActionInterface::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 325 · prototype

```
Result testing::ActionInterface::Perform(const ArgumentTuple & args)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820397"></a>

## testing::ActionInterface::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 328 · prototype

```
testing::ActionInterface::GTEST_DISALLOW_COPY_AND_ASSIGN_(ActionInterface)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820398"></a>

## testing::Action::ActionAdapter::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 347 · function

```
internal::Function<F>::Result testing::Action::ActionAdapter::operator ()(Args &&...args)
```

AST · строки 347–350

```
348 Возвращает impl_->Perform( ::std::forward_as_tuple(::std::forward<Args>(args)...))
```

<a id="sym-1820399"></a>

## testing::Action::Action

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 359 · function

```
testing::Action::Action()
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-1820400"></a>

## testing::Action::Action

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 367 · function

```
testing::Action::Action(G && fun)
```

AST · строки 367–367

```
367 Инициализирует — : fun_(::std::forward<G>(fun))
367 Пустое тело функции.
```

<a id="sym-1820401"></a>

## testing::Action::Action

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 370 · function

```
testing::Action::Action(ActionInterface<F> * impl)
```

AST · строки 370–371

```
371 Инициализирует — : fun_(ActionAdapter{::std::shared_ptr<ActionInterface<F>>(impl)})
371 Пустое тело функции.
```

<a id="sym-1820402"></a>

## testing::Action::Action

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 377 · function

```
testing::Action::Action(const Action<Func> & action)
```

AST · строки 377–377

```
377 Инициализирует — : fun_(action.fun_)
377 Пустое тело функции.
```

<a id="sym-1820403"></a>

## testing::Action::IsDoDefault

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 380 · function

```
bool testing::Action::IsDoDefault() const
```

Результат определяет оператор == для левого операнда fun_ и правого операнда nullptr.

AST · строки 380–380

```
380 Возвращает fun_ == nullptr
```

<a id="sym-1820404"></a>

## testing::Action::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 388 · function

```
Result testing::Action::Perform(ArgumentTuple args) const
```

AST · строки 388–393

```
389 Если (IsDoDefault())
390   Вызывает internal::IllegalDoDefault(__FILE__, __LINE__)
392 Возвращает internal::Apply(fun_, ::std::move(args))
```

<a id="sym-1820405"></a>

## testing::PolymorphicAction::PolymorphicAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 427 · function

```
testing::PolymorphicAction::PolymorphicAction(const Impl & impl)
```

AST · строки 427–427

```
427 Инициализирует — : impl_(impl)
427 Пустое тело функции.
```

<a id="sym-1820406"></a>

## testing::PolymorphicAction::operator Action<F>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 430 · function

```
testing::PolymorphicAction::operator Action<F>() const
```

Границы Ctags · строки 430–432

```
431 Возвращает Action<F>(new MonomorphicImpl<F>(impl_))
```

<a id="sym-1820407"></a>

## testing::PolymorphicAction::MonomorphicImpl::MonomorphicImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 441 · function

```
testing::PolymorphicAction::MonomorphicImpl::MonomorphicImpl(const Impl & impl)
```

AST · строки 441–441

```
441 Инициализирует — : impl_(impl)
441 Пустое тело функции.
```

<a id="sym-1820408"></a>

## testing::PolymorphicAction::MonomorphicImpl::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 443 · function

```
Result testing::PolymorphicAction::MonomorphicImpl::Perform(const ArgumentTuple & args)
```

AST · строки 443–445

```
444 Возвращает impl_.template Perform<Result>(args)
```

<a id="sym-1820409"></a>

## testing::PolymorphicAction::MonomorphicImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 450 · prototype

```
testing::PolymorphicAction::MonomorphicImpl::GTEST_DISALLOW_ASSIGN_(MonomorphicImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820410"></a>

## testing::PolymorphicAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 455 · prototype

```
testing::PolymorphicAction::GTEST_DISALLOW_ASSIGN_(PolymorphicAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820411"></a>

## testing::MakeAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 461 · function

```
Action<F> testing::MakeAction(ActionInterface<F> * impl)
```

AST · строки 461–463

```
462 Возвращает Action<F>(impl)
```

<a id="sym-1820412"></a>

## testing::MakePolymorphicAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 473 · function

```
PolymorphicAction<Impl> testing::MakePolymorphicAction(const Impl & impl)
```

AST · строки 473–475

```
474 Возвращает PolymorphicAction<Impl>(impl)
```

<a id="sym-1820413"></a>

## testing::internal::ByMoveWrapper::ByMoveWrapper

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 483 · function

```
testing::internal::ByMoveWrapper::ByMoveWrapper(T value)
```

AST · строки 483–483

```
483 Инициализирует — : payload(std::move(value))
483 Пустое тело функции.
```

<a id="sym-1820414"></a>

## testing::internal::ReturnAction::ReturnAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 520 · function

```
testing::internal::ReturnAction::ReturnAction(R value)
```

AST · строки 520–520

```
520 Инициализирует — : value_(new R(std::move(value)))
520 Пустое тело функции.
```

<a id="sym-1820415"></a>

## testing::internal::ReturnAction::operator Action<F>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 525 · function

```
testing::internal::ReturnAction::operator Action<F>() const
```

Границы Ctags · строки 525–541

```
534 Операция — typedef typename Function<F>::Result Result;
535 Вызывает GTEST_COMPILE_ASSERT_( !std::is_reference<Result>::value, use_ReturnRef_instead_of_Return_to_return_a_reference)
538 Операция — static_assert(!std::is_void<Result>::value, "Can't use Return() on an action expected to return `void`.");
540 Возвращает Action<F>(new Impl<R, F>(value_))
```

<a id="sym-1820416"></a>

## testing::internal::ReturnAction::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 558 · function

```
testing::internal::ReturnAction::Impl::Impl(const std::shared_ptr<R> & value)
```

AST · строки 558–560

```
559 Инициализирует — : value_before_cast_(*value), value_(ImplicitCast_<Result>(value_before_cast_))
560 Пустое тело функции.
```

<a id="sym-1820417"></a>

## testing::internal::ReturnAction::Impl::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 562 · function

```
Result testing::internal::ReturnAction::Impl::Perform(const ArgumentTuple &)
```

AST · строки 562–562

```
562 Возвращает value_
```

<a id="sym-1820418"></a>

## testing::internal::ReturnAction::Impl::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 572 · prototype

```
testing::internal::ReturnAction::Impl::GTEST_DISALLOW_COPY_AND_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820419"></a>

## testing::internal::ReturnAction::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 583 · function

```
testing::internal::ReturnAction::Impl::Impl(const std::shared_ptr<R> & wrapper)
```

AST · строки 583–584

```
584 Инициализирует — : performed_(false), wrapper_(wrapper)
584 Пустое тело функции.
```

<a id="sym-1820420"></a>

## testing::internal::ReturnAction::Impl::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 586 · function

```
Result testing::internal::ReturnAction::Impl::Perform(const ArgumentTuple &)
```

AST · строки 586–591

```
587 Операция — GTEST_CHECK_(!performed_) << "A ByMove() action should only be performed once."
589 Записывает в performed_ значение true
590 Возвращает std::move(wrapper_->payload)
```

<a id="sym-1820421"></a>

## testing::internal::ReturnAction::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 597 · prototype

```
testing::internal::ReturnAction::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820422"></a>

## testing::internal::ReturnAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 602 · prototype

```
testing::internal::ReturnAction::GTEST_DISALLOW_ASSIGN_(ReturnAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820423"></a>

## testing::internal::ReturnNullAction::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 612 · function

```
Result testing::internal::ReturnNullAction::Perform(const ArgumentTuple &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 612–614

```
613 Возвращает nullptr
```

<a id="sym-1820424"></a>

## testing::internal::ReturnVoidAction::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 622 · function

```
void testing::internal::ReturnVoidAction::Perform(const ArgumentTuple &)
```

AST · строки 622–624

```
623 Операция — static_assert(std::is_void<Result>::value, "Result should be void.");
```

<a id="sym-1820425"></a>

## testing::internal::ReturnRefAction::ReturnRefAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 634 · function

```
testing::internal::ReturnRefAction::ReturnRefAction(T & ref)
```

AST · строки 634–634

```
634 Инициализирует — : ref_(ref)
634 Пустое тело функции.
```

<a id="sym-1820426"></a>

## testing::internal::ReturnRefAction::operator Action<F>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 639 · function

```
testing::internal::ReturnRefAction::operator Action<F>() const
```

Границы Ctags · строки 639–647

```
640 Операция — typedef typename Function<F>::Result Result;
644 Вызывает GTEST_COMPILE_ASSERT_(std::is_reference<Result>::value, use_Return_instead_of_ReturnRef_to_return_a_value)
646 Возвращает Action<F>(new Impl<F>(ref_))
```

<a id="sym-1820427"></a>

## testing::internal::ReturnRefAction::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 657 · function

```
testing::internal::ReturnRefAction::Impl::Impl(T & ref)
```

AST · строки 657–657

```
657 Инициализирует — : ref_(ref)
657 Пустое тело функции.
```

<a id="sym-1820428"></a>

## testing::internal::ReturnRefAction::Impl::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 659 · function

```
Result testing::internal::ReturnRefAction::Impl::Perform(const ArgumentTuple &)
```

AST · строки 659–659

```
659 Возвращает ref_
```

<a id="sym-1820429"></a>

## testing::internal::ReturnRefAction::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 664 · prototype

```
testing::internal::ReturnRefAction::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820430"></a>

## testing::internal::ReturnRefAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 669 · prototype

```
testing::internal::ReturnRefAction::GTEST_DISALLOW_ASSIGN_(ReturnRefAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820431"></a>

## testing::internal::ReturnRefOfCopyAction::ReturnRefOfCopyAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 680 · function

```
testing::internal::ReturnRefOfCopyAction::ReturnRefOfCopyAction(const T & value)
```

AST · строки 680–680

```
680 Инициализирует — : value_(value)
680 Пустое тело функции.
```

<a id="sym-1820432"></a>

## testing::internal::ReturnRefOfCopyAction::operator Action<F>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 685 · function

```
testing::internal::ReturnRefOfCopyAction::operator Action<F>() const
```

Границы Ctags · строки 685–694

```
686 Операция — typedef typename Function<F>::Result Result;
690 Вызывает GTEST_COMPILE_ASSERT_( std::is_reference<Result>::value, use_Return_instead_of_ReturnRefOfCopy_to_return_a_value)
693 Возвращает Action<F>(new Impl<F>(value_))
```

<a id="sym-1820433"></a>

## testing::internal::ReturnRefOfCopyAction::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 704 · function

```
testing::internal::ReturnRefOfCopyAction::Impl::Impl(const T & value)
```

AST · строки 704–704

```
704 Инициализирует — : value_(value)
704 Пустое тело функции.
```

<a id="sym-1820434"></a>

## testing::internal::ReturnRefOfCopyAction::Impl::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 706 · function

```
Result testing::internal::ReturnRefOfCopyAction::Impl::Perform(const ArgumentTuple &)
```

AST · строки 706–706

```
706 Возвращает value_
```

<a id="sym-1820435"></a>

## testing::internal::ReturnRefOfCopyAction::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 711 · prototype

```
testing::internal::ReturnRefOfCopyAction::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820436"></a>

## testing::internal::ReturnRefOfCopyAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 716 · prototype

```
testing::internal::ReturnRefOfCopyAction::GTEST_DISALLOW_ASSIGN_(ReturnRefOfCopyAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820437"></a>

## testing::internal::DoDefaultAction::operator Action<F>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 725 · function

```
testing::internal::DoDefaultAction::operator Action<F>() const
```

Границы Ctags · строки 725–725

```
725 Возвращает Action<F>()
```

<a id="sym-1820438"></a>

## testing::internal::AssignAction::AssignAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 733 · function

```
testing::internal::AssignAction::AssignAction(T1 * ptr,T2 value)
```

AST · строки 733–733

```
733 Инициализирует — : ptr_(ptr), value_(value)
733 Пустое тело функции.
```

<a id="sym-1820439"></a>

## testing::internal::AssignAction::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 736 · function

```
void testing::internal::AssignAction::Perform(const ArgumentTuple &) const
```

AST · строки 736–738

```
737 Записывает в *ptr_ значение value_
```

<a id="sym-1820440"></a>

## testing::internal::AssignAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 744 · prototype

```
testing::internal::AssignAction::GTEST_DISALLOW_ASSIGN_(AssignAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820441"></a>

## testing::internal::SetErrnoAndReturnAction::SetErrnoAndReturnAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 754 · function

```
testing::internal::SetErrnoAndReturnAction::SetErrnoAndReturnAction(int errno_value,T result)
```

AST · строки 754–756

```
755 Инициализирует — : errno_(errno_value), result_(result)
756 Пустое тело функции.
```

<a id="sym-1820442"></a>

## testing::internal::SetErrnoAndReturnAction::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 758 · function

```
Result testing::internal::SetErrnoAndReturnAction::Perform(const ArgumentTuple &) const
```

AST · строки 758–761

```
759 Записывает в errno значение errno_
760 Возвращает result_
```

<a id="sym-1820443"></a>

## testing::internal::SetErrnoAndReturnAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 767 · prototype

```
testing::internal::SetErrnoAndReturnAction::GTEST_DISALLOW_ASSIGN_(SetErrnoAndReturnAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820444"></a>

## testing::internal::SetArgumentPointeeAction::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 779 · function

```
void testing::internal::SetArgumentPointeeAction::operator ()(const Args &...args) const
```

AST · строки 779–781

```
780 Записывает в *::std::get<N>(std::tie(args...)) значение value
```

<a id="sym-1820445"></a>

## testing::internal::InvokeMethodAction::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 791 · function

```
decltype((obj_ptr->* method_ptr)(std::forward<Args> (args)...)) testing::internal::InvokeMethodAction::operator ()(Args &&...args) const
```

AST с фрагментами · строки 791–794

```
793 Возвращает (obj_ptr->*method_ptr)(std::forward<Args>(args)...)
```

<a id="sym-1820446"></a>

## testing::internal::InvokeWithoutArgsAction::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 808 · function

```
decltype(function_impl ()) testing::internal::InvokeWithoutArgsAction::operator ()(const Args &...)
```

Возвращает результат function_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–810

```
809 Возвращает function_impl()
```

<a id="sym-1820447"></a>

## testing::internal::InvokeMethodWithoutArgsAction::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 822 · function

```
ReturnType testing::internal::InvokeMethodWithoutArgsAction::operator ()(const Args &...) const
```

AST с фрагментами · строки 822–824

```
823 Возвращает (obj_ptr->*method_ptr)()
```

<a id="sym-1820448"></a>

## testing::internal::IgnoreResultAction::IgnoreResultAction

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 831 · function

```
testing::internal::IgnoreResultAction::IgnoreResultAction(const A & action)
```

AST · строки 831–831

```
831 Инициализирует — : action_(action)
831 Пустое тело функции.
```

<a id="sym-1820449"></a>

## testing::internal::IgnoreResultAction::operator Action<F>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 834 · function

```
testing::internal::IgnoreResultAction::operator Action<F>() const
```

Границы Ctags · строки 834–849

```
843 Операция — typedef typename internal::Function<F>::Result Result;
846 Операция — static_assert(std::is_void<Result>::value, "Result type should be void.");
848 Возвращает Action<F>(new Impl<F>(action_))
```

<a id="sym-1820450"></a>

## testing::internal::IgnoreResultAction::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 858 · function

```
testing::internal::IgnoreResultAction::Impl::Impl(const A & action)
```

AST · строки 858–858

```
858 Инициализирует — : action_(action)
858 Пустое тело функции.
```

<a id="sym-1820451"></a>

## testing::internal::IgnoreResultAction::Impl::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 860 · function

```
void testing::internal::IgnoreResultAction::Impl::Perform(const ArgumentTuple & args)
```

Передаёт управление action_.Perform с аргументами args. Сам вызов записан как отдельная инструкция.

AST · строки 860–863

```
862 Вызывает action_.Perform(args)
```

<a id="sym-1820452"></a>

## testing::internal::IgnoreResultAction::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 873 · prototype

```
testing::internal::IgnoreResultAction::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820453"></a>

## testing::internal::IgnoreResultAction::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 878 · prototype

```
testing::internal::IgnoreResultAction::GTEST_DISALLOW_ASSIGN_(IgnoreResultAction)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820454"></a>

## testing::internal::WithArgsAction::operator Action<R(Args...)>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 888 · function

```
testing::internal::WithArgsAction::operator Action<R(Args...)>() const
```

Границы Ctags · строки 888–896

```
889 Объявляет — Action<R(typename std::tuple_element<I, std::tuple<Args...>>::type...)> converted(action);
892 Возвращает [converted](Args... args) -> R { return converted.Perform(std::forward_as_tuple( std::get<I>(std::forward_as_tuple(std::forward<Args>(args)...))...)); }
```

<a id="sym-1820455"></a>

## testing::internal::WithArgsAction::operator Action<R(Args...)>::__anonaaa0bc630102

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 892 · function

```
R testing::internal::WithArgsAction::operator Action<R(Args...)>::__anonaaa0bc630102(Args... args)
```

Лямбда AST · строки 892–895

```
892 Захват лямбды — [converted]
893 Возвращает converted.Perform(std::forward_as_tuple( std::get<I>(std::forward_as_tuple(std::forward<Args>(args)...))...))
```

<a id="sym-1820456"></a>

## testing::internal::DoAllAction::Convert

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 903 · function

```
std::vector<Action<void (Args...)>> testing::internal::DoAllAction::Convert(IndexSequence<I...>) const
```

AST · строки 903–905

```
904 Возвращает {std::get<I>(actions)...}
```

<a id="sym-1820457"></a>

## testing::internal::DoAllAction::operator Action<R(Args...)>

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 911 · function

```
testing::internal::DoAllAction::operator Action<R(Args...)>() const
```

Границы Ctags · строки 911–925

```
912 Операция — struct Op { std::vector<Action<void(Args...)>> converted; Action<R(Args...)> last; R operator()(Args... args) const { auto tuple_args = std::forward_as_tuple(std::forward<Args>(args)...); for (auto& a : converted) { a.Perform(tuple_args); } return last.Perform(tuple_args); } }
923 Возвращает Op{Convert<Args...>(MakeIndexSequence<sizeof...(Actions) - 1>()), std::get<sizeof...(Actions) - 1>(actions)}
```

<a id="sym-1820458"></a>

## testing::internal::DoAllAction::operator Action<R(Args...)>::Op::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 915 · function

```
R testing::internal::DoAllAction::operator Action<R(Args...)>::Op::operator ()(Args...args) const
```

AST · строки 915–921

```
916 Объявляет — auto tuple_args = std::forward_as_tuple(std::forward<Args>(args)...);
917 Перебор — for (auto& a : converted)
918   Вызывает a.Perform(tuple_args)
920 Возвращает last.Perform(tuple_args)
```

<a id="sym-1820459"></a>

## testing::DoAll

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 965 · function

```
internal::DoAllAction<typename std::decay<Action>::type...> testing::DoAll(Action &&...action)
```

AST · строки 965–968

```
967 Возвращает {std::forward_as_tuple(std::forward<Action>(action)...)}
```

<a id="sym-1820460"></a>

## testing::WithArg

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 977 · function

```
internal::WithArgsAction<typename std::decay<InnerAction>::type,k> testing::WithArg(InnerAction && action)
```

AST · строки 977–979

```
978 Возвращает {std::forward<InnerAction>(action)}
```

<a id="sym-1820461"></a>

## testing::WithArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 987 · function

```
internal::WithArgsAction<typename std::decay<InnerAction>::type,k,ks...> testing::WithArgs(InnerAction && action)
```

AST · строки 987–989

```
988 Возвращает {std::forward<InnerAction>(action)}
```

<a id="sym-1820462"></a>

## testing::WithoutArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 997 · function

```
internal::WithArgsAction<typename std::decay<InnerAction>::type> testing::WithoutArgs(InnerAction && action)
```

AST · строки 997–999

```
998 Возвращает {std::forward<InnerAction>(action)}
```

<a id="sym-1820463"></a>

## testing::Return

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1005 · function

```
internal::ReturnAction<R> testing::Return(R value)
```

AST · строки 1005–1007

```
1006 Возвращает internal::ReturnAction<R>(std::move(value))
```

<a id="sym-1820464"></a>

## testing::ReturnNull

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1010 · function

```
PolymorphicAction<internal::ReturnNullAction> testing::ReturnNull()
```

AST · строки 1010–1012

```
1011 Возвращает MakePolymorphicAction(internal::ReturnNullAction())
```

<a id="sym-1820465"></a>

## testing::Return

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1015 · function

```
PolymorphicAction<internal::ReturnVoidAction> testing::Return()
```

AST · строки 1015–1017

```
1016 Возвращает MakePolymorphicAction(internal::ReturnVoidAction())
```

<a id="sym-1820466"></a>

## testing::ReturnRef

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1021 · function

```
internal::ReturnRefAction<R> testing::ReturnRef(R & x)
```

AST · строки 1021–1023

```
1022 Возвращает internal::ReturnRefAction<R>(x)
```

<a id="sym-1820467"></a>

## testing::ReturnRefOfCopy

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1029 · function

```
internal::ReturnRefOfCopyAction<R> testing::ReturnRefOfCopy(const R & x)
```

AST · строки 1029–1031

```
1030 Возвращает internal::ReturnRefOfCopyAction<R>(x)
```

<a id="sym-1820468"></a>

## testing::ByMove

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1038 · function

```
internal::ByMoveWrapper<R> testing::ByMove(R x)
```

AST · строки 1038–1040

```
1039 Возвращает internal::ByMoveWrapper<R>(std::move(x))
```

<a id="sym-1820469"></a>

## testing::DoDefault

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1043 · function

```
internal::DoDefaultAction testing::DoDefault()
```

Возвращает результат internal::DoDefaultAction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1045

```
1044 Возвращает internal::DoDefaultAction()
```

<a id="sym-1820470"></a>

## testing::SetArgPointee

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1050 · function

```
internal::SetArgumentPointeeAction<N,T> testing::SetArgPointee(T x)
```

AST · строки 1050–1052

```
1051 Возвращает {std::move(x)}
```

<a id="sym-1820471"></a>

## testing::SetArgumentPointee

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1056 · function

```
internal::SetArgumentPointeeAction<N,T> testing::SetArgumentPointee(T x)
```

AST · строки 1056–1058

```
1057 Возвращает {std::move(x)}
```

<a id="sym-1820472"></a>

## testing::Assign

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1062 · function

```
PolymorphicAction<internal::AssignAction<T1,T2>> testing::Assign(T1 * ptr,T2 val)
```

AST · строки 1062–1064

```
1063 Возвращает MakePolymorphicAction(internal::AssignAction<T1, T2>(ptr, val))
```

<a id="sym-1820473"></a>

## testing::SetErrnoAndReturn

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1071 · function

```
PolymorphicAction<internal::SetErrnoAndReturnAction<T>> testing::SetErrnoAndReturn(int errval,T result)
```

AST · строки 1071–1074

```
1072 Возвращает MakePolymorphicAction( internal::SetErrnoAndReturnAction<T>(errval, result))
```

<a id="sym-1820474"></a>

## testing::Invoke

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1085 · function

```
std::decay<FunctionImpl>::type testing::Invoke(FunctionImpl && function_impl)
```

AST · строки 1085–1087

```
1086 Возвращает std::forward<FunctionImpl>(function_impl)
```

<a id="sym-1820475"></a>

## testing::Invoke

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1092 · function

```
internal::InvokeMethodAction<Class,MethodPtr> testing::Invoke(Class * obj_ptr,MethodPtr method_ptr)
```

AST · строки 1092–1095

```
1094 Возвращает {obj_ptr, method_ptr}
```

<a id="sym-1820476"></a>

## testing::InvokeWithoutArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1100 · function

```
internal::InvokeWithoutArgsAction<typename std::decay<FunctionImpl>::type> testing::InvokeWithoutArgs(FunctionImpl function_impl)
```

AST · строки 1100–1102

```
1101 Возвращает {std::move(function_impl)}
```

<a id="sym-1820477"></a>

## testing::InvokeWithoutArgs

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1107 · function

```
internal::InvokeMethodWithoutArgsAction<Class,MethodPtr> testing::InvokeWithoutArgs(Class * obj_ptr,MethodPtr method_ptr)
```

AST · строки 1107–1110

```
1109 Возвращает {obj_ptr, method_ptr}
```

<a id="sym-1820478"></a>

## testing::IgnoreResult

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1116 · function

```
internal::IgnoreResultAction<A> testing::IgnoreResult(const A & an_action)
```

AST · строки 1116–1118

```
1117 Возвращает internal::IgnoreResultAction<A>(an_action)
```

<a id="sym-1820479"></a>

## testing::ByRef

Source/ThirdParty/GoogleTest/include/gmock/gmock-actions.h, строка 1131 · function

```
::std::reference_wrapper<T> testing::ByRef(T & l_value)
```

AST · строки 1131–1133

```
1132 Возвращает ::std::reference_wrapper<T>(l_value)
```

<a id="sym-1820480"></a>

## testing::CardinalityInterface::~CardinalityInterface

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 66 · function

```
testing::CardinalityInterface::~CardinalityInterface()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1820481"></a>

## testing::CardinalityInterface::ConservativeLowerBound

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 70 · function

```
int testing::CardinalityInterface::ConservativeLowerBound() const
```

AST · строки 70–70

```
70 Возвращает 0
```

<a id="sym-1820482"></a>

## testing::CardinalityInterface::ConservativeUpperBound

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 71 · function

```
int testing::CardinalityInterface::ConservativeUpperBound() const
```

AST · строки 71–71

```
71 Возвращает INT_MAX
```

<a id="sym-1820483"></a>

## testing::CardinalityInterface::IsSatisfiedByCallCount

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 75 · prototype

```
bool testing::CardinalityInterface::IsSatisfiedByCallCount(int call_count) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820484"></a>

## testing::CardinalityInterface::IsSaturatedByCallCount

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 79 · prototype

```
bool testing::CardinalityInterface::IsSaturatedByCallCount(int call_count) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820485"></a>

## testing::CardinalityInterface::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 82 · prototype

```
void testing::CardinalityInterface::DescribeTo(::std::ostream * os) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1820486"></a>

## testing::Cardinality::Cardinality

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 93 · function

```
testing::Cardinality::Cardinality()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1820487"></a>

## testing::Cardinality::Cardinality

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 96 · function

```
testing::Cardinality::Cardinality(const CardinalityInterface * impl)
```

AST · строки 96–96

```
96 Инициализирует — : impl_(impl)
96 Пустое тело функции.
```

<a id="sym-1820488"></a>

## testing::Cardinality::ConservativeLowerBound

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 100 · function

```
int testing::Cardinality::ConservativeLowerBound() const
```

Возвращает результат impl_->ConservativeLowerBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает impl_->ConservativeLowerBound()
```

<a id="sym-1820489"></a>

## testing::Cardinality::ConservativeUpperBound

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 101 · function

```
int testing::Cardinality::ConservativeUpperBound() const
```

Возвращает результат impl_->ConservativeUpperBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает impl_->ConservativeUpperBound()
```

<a id="sym-1820490"></a>

## testing::Cardinality::IsSatisfiedByCallCount

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 105 · function

```
bool testing::Cardinality::IsSatisfiedByCallCount(int call_count) const
```

Возвращает результат impl_->IsSatisfiedByCallCount с аргументами call_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает impl_->IsSatisfiedByCallCount(call_count)
```

<a id="sym-1820491"></a>

## testing::Cardinality::IsSaturatedByCallCount

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 111 · function

```
bool testing::Cardinality::IsSaturatedByCallCount(int call_count) const
```

Возвращает результат impl_->IsSaturatedByCallCount с аргументами call_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает impl_->IsSaturatedByCallCount(call_count)
```

<a id="sym-1820492"></a>

## testing::Cardinality::IsOverSaturatedByCallCount

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 117 · function

```
bool testing::Cardinality::IsOverSaturatedByCallCount(int call_count) const
```

AST · строки 117–120

```
118 Возвращает impl_->IsSaturatedByCallCount(call_count) && !impl_->IsSatisfiedByCallCount(call_count)
```

<a id="sym-1820493"></a>

## testing::Cardinality::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 123 · function

```
void testing::Cardinality::DescribeTo(::std::ostream * os) const
```

Передаёт управление impl_->DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает impl_->DescribeTo(os)
```

<a id="sym-1820494"></a>

## testing::Cardinality::DescribeActualCallCountTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 126 · prototype

```
void testing::Cardinality::DescribeActualCallCountTo(int actual_call_count,::std::ostream * os)
```

Комментарий исходника

```
Describes the given actual call count to an ostream.
```

<a id="sym-1820495"></a>

## testing::AtLeast

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 134 · prototype

```
GTEST_API_ Cardinality testing::AtLeast(int n)
```

Комментарий исходника

```
Creates a cardinality that allows at least n calls.
```

<a id="sym-1820496"></a>

## testing::AtMost

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 137 · prototype

```
GTEST_API_ Cardinality testing::AtMost(int n)
```

Комментарий исходника

```
Creates a cardinality that allows at most n calls.
```

<a id="sym-1820497"></a>

## testing::AnyNumber

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 140 · prototype

```
GTEST_API_ Cardinality testing::AnyNumber()
```

Комментарий исходника

```
Creates a cardinality that allows any number of calls.
```

<a id="sym-1820498"></a>

## testing::Between

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 143 · prototype

```
GTEST_API_ Cardinality testing::Between(int min,int max)
```

Комментарий исходника

```
Creates a cardinality that allows between min and max calls.
```

<a id="sym-1820499"></a>

## testing::Exactly

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 146 · prototype

```
GTEST_API_ Cardinality testing::Exactly(int n)
```

Комментарий исходника

```
Creates a cardinality that allows exactly n calls.
```

<a id="sym-1820500"></a>

## testing::MakeCardinality

Source/ThirdParty/GoogleTest/include/gmock/gmock-cardinalities.h, строка 149 · function

```
Cardinality testing::MakeCardinality(const CardinalityInterface * c)
```

Возвращает результат Cardinality с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает Cardinality(c)
```

<a id="sym-1820501"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 73 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<> & args)
```

AST · строки 73–78

```
74 Возвращает impl->template gmock_PerformImpl<>(args, ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820502"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 81 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0> & args)
```

AST · строки 81–86

```
82 Возвращает impl->template gmock_PerformImpl<A0>(args, std::get<0>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820503"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 89 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1> & args)
```

AST · строки 89–94

```
90 Возвращает impl->template gmock_PerformImpl<A0, A1>(args, std::get<0>(args), std::get<1>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820504"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 97 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2> & args)
```

AST · строки 97–102

```
98 Возвращает impl->template gmock_PerformImpl<A0, A1, A2>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820505"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 105 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3> & args)
```

AST · строки 105–110

```
106 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820506"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 113 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3,A4> & args)
```

AST · строки 113–119

```
115 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3, A4>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), std::get<4>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820507"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 123 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3,A4,A5> & args)
```

AST · строки 123–129

```
125 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3, A4, A5>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), std::get<4>(args), std::get<5>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820508"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 133 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3,A4,A5,A6> & args)
```

AST · строки 133–139

```
135 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3, A4, A5, A6>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), std::get<4>(args), std::get<5>(args), std::get<6>(args), ExcessiveArg(), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820509"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 143 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3,A4,A5,A6,A7> & args)
```

AST · строки 143–149

```
145 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3, A4, A5, A6, A7>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), std::get<4>(args), std::get<5>(args), std::get<6>(args), std::get<7>(args), ExcessiveArg(), ExcessiveArg())
```

<a id="sym-1820510"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 153 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3,A4,A5,A6,A7,A8> & args)
```

AST · строки 153–160

```
155 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3, A4, A5, A6, A7, A8>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), std::get<4>(args), std::get<5>(args), std::get<6>(args), std::get<7>(args), std::get<8>(args), ExcessiveArg())
```

<a id="sym-1820511"></a>

## testing::internal::ActionHelper::Perform

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 164 · function

```
Result testing::internal::ActionHelper::Perform(Impl * impl,const::std::tuple<A0,A1,A2,A3,A4,A5,A6,A7,A8,A9> & args)
```

AST · строки 164–171

```
166 Возвращает impl->template gmock_PerformImpl<A0, A1, A2, A3, A4, A5, A6, A7, A8, A9>(args, std::get<0>(args), std::get<1>(args), std::get<2>(args), std::get<3>(args), std::get<4>(args), std::get<5>(args), std::get<6>(args), std::get<7>(args), std::get<8>(args), std::get<9>(args))
```

<a id="sym-1820512"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1644 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1644–1646

```
1645 Возвращает f()
```

<a id="sym-1820513"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1648 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1)
```

Возвращает результат f с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1650

```
1649 Возвращает f(a1)
```

<a id="sym-1820514"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1652 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2)
```

Возвращает результат f с аргументами a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1654

```
1653 Возвращает f(a1, a2)
```

<a id="sym-1820515"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1656 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3)
```

Возвращает результат f с аргументами a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1656–1658

```
1657 Возвращает f(a1, a2, a3)
```

<a id="sym-1820516"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1661 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4)
```

Возвращает результат f с аргументами a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1661–1663

```
1662 Возвращает f(a1, a2, a3, a4)
```

<a id="sym-1820517"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1666 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

Возвращает результат f с аргументами a1, a2, a3, a4, a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1666–1668

```
1667 Возвращает f(a1, a2, a3, a4, a5)
```

<a id="sym-1820518"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1671 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

Возвращает результат f с аргументами a1, a2, a3, a4, a5, a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1671–1673

```
1672 Возвращает f(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1820519"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1676 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

Возвращает результат f с аргументами a1, a2, a3, a4, a5, a6, a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1676–1679

```
1678 Возвращает f(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1820520"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1682 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

Возвращает результат f с аргументами a1, a2, a3, a4, a5, a6, a7, a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1682–1685

```
1684 Возвращает f(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1820521"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1689 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

Возвращает результат f с аргументами a1, a2, a3, a4, a5, a6, a7, a8, a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1689–1692

```
1691 Возвращает f(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1820522"></a>

## testing::internal::invoke_argument::InvokeArgumentAdl

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1696 · function

```
R testing::internal::invoke_argument::InvokeArgumentAdl(AdlTag,F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9,A10 a10)
```

Возвращает результат f с аргументами a1, a2, a3, a4, a5, a6, a7, a8, a9, a10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1696–1699

```
1698 Возвращает f(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
```

<a id="sym-1820523"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1703 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_0_VALUE_PARAMS ())
```

AST · строки 1703–1710

```
1706 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1707 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args))
```

<a id="sym-1820524"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1712 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_1_VALUE_PARAMS (p0))
```

AST · строки 1712–1719

```
1715 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1716 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0)
```

<a id="sym-1820525"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1721 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_2_VALUE_PARAMS (p0,p1))
```

AST · строки 1721–1728

```
1724 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1725 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1)
```

<a id="sym-1820526"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1730 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_3_VALUE_PARAMS (p0,p1,p2))
```

AST · строки 1730–1737

```
1733 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1734 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2)
```

<a id="sym-1820527"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1739 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_4_VALUE_PARAMS (p0,p1,p2,p3))
```

AST · строки 1739–1746

```
1742 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1743 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3)
```

<a id="sym-1820528"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1748 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_5_VALUE_PARAMS (p0,p1,p2,p3,p4))
```

AST · строки 1748–1755

```
1751 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1752 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3, p4)
```

<a id="sym-1820529"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1757 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_6_VALUE_PARAMS (p0,p1,p2,p3,p4,p5))
```

AST · строки 1757–1764

```
1760 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1761 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3, p4, p5)
```

<a id="sym-1820530"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1766 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_7_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6))
```

AST · строки 1766–1773

```
1769 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1770 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3, p4, p5, p6)
```

<a id="sym-1820531"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1775 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_8_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6,p7))
```

AST · строки 1775–1782

```
1778 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1779 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3, p4, p5, p6, p7)
```

<a id="sym-1820532"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1784 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_9_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6,p7,p8))
```

AST · строки 1784–1791

```
1787 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1788 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-1820533"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1793 · function

```
testing::ACTION_TEMPLATE(InvokeArgument,HAS_1_TEMPLATE_PARAMS (int,k),AND_10_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6,p7,p8,p9))
```

AST · строки 1793–1800

```
1796 Объявляет — using internal::invoke_argument::InvokeArgumentAdl;
1797 Возвращает InvokeArgumentAdl<return_type>( internal::invoke_argument::AdlTag(), ::std::get<k>(args), p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
```

<a id="sym-1820534"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1807 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_0_VALUE_PARAMS ())
```

Границы Ctags · строки 1807–1811

```
1810 Возвращает new T()
```

<a id="sym-1820535"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1813 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_1_VALUE_PARAMS (p0))
```

Границы Ctags · строки 1813–1817

```
1816 Возвращает new T(p0)
```

<a id="sym-1820536"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1819 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_2_VALUE_PARAMS (p0,p1))
```

Границы Ctags · строки 1819–1823

```
1822 Возвращает new T(p0, p1)
```

<a id="sym-1820537"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1825 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_3_VALUE_PARAMS (p0,p1,p2))
```

Границы Ctags · строки 1825–1829

```
1828 Возвращает new T(p0, p1, p2)
```

<a id="sym-1820538"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1831 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_4_VALUE_PARAMS (p0,p1,p2,p3))
```

Границы Ctags · строки 1831–1835

```
1834 Возвращает new T(p0, p1, p2, p3)
```

<a id="sym-1820539"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1837 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_5_VALUE_PARAMS (p0,p1,p2,p3,p4))
```

Границы Ctags · строки 1837–1841

```
1840 Возвращает new T(p0, p1, p2, p3, p4)
```

<a id="sym-1820540"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1843 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_6_VALUE_PARAMS (p0,p1,p2,p3,p4,p5))
```

Границы Ctags · строки 1843–1847

```
1846 Возвращает new T(p0, p1, p2, p3, p4, p5)
```

<a id="sym-1820541"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1849 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_7_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6))
```

Границы Ctags · строки 1849–1853

```
1852 Возвращает new T(p0, p1, p2, p3, p4, p5, p6)
```

<a id="sym-1820542"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1855 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_8_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6,p7))
```

Границы Ctags · строки 1855–1859

```
1858 Возвращает new T(p0, p1, p2, p3, p4, p5, p6, p7)
```

<a id="sym-1820543"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1861 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_9_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6,p7,p8))
```

Границы Ctags · строки 1861–1865

```
1864 Возвращает new T(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-1820544"></a>

## testing::ACTION_TEMPLATE

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-actions.h, строка 1867 · function

```
testing::ACTION_TEMPLATE(ReturnNew,HAS_1_TEMPLATE_PARAMS (typename,T),AND_10_VALUE_PARAMS (p0,p1,p2,p3,p4,p5,p6,p7,p8,p9))
```

Границы Ctags · строки 1867–1871

```
1870 Возвращает new T(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
```

<a id="sym-1820545"></a>

## testing::internal::AdjustConstness_const

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-function-mockers.h, строка 93 · function

```
const MockType * testing::internal::AdjustConstness_const(const MockType * mock)
```

AST · строки 93–95

```
94 Возвращает mock
```

<a id="sym-1820546"></a>

## testing::internal::AdjustConstness_

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-function-mockers.h, строка 100 · function

```
MockType * testing::internal::AdjustConstness_(const MockType * mock)
```

AST · строки 100–102

```
101 Возвращает const_cast<MockType*>(mock)
```

<a id="sym-1820547"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 84 · function

```
testing::NiceMock::NiceMock()
```

AST · строки 84–87

```
85 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820548"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 92 · function

```
testing::NiceMock::NiceMock(const A1 & a1)
```

AST · строки 92–95

```
92 Инициализирует — : MockClass(a1)
93 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820549"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 97 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2)
```

AST · строки 97–100

```
97 Инициализирует — : MockClass(a1, a2)
98 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820550"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 103 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3)
```

AST · строки 103–106

```
103 Инициализирует — : MockClass(a1, a2, a3)
104 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820551"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 109 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4)
```

AST · строки 109–113

```
110 Инициализирует — : MockClass(a1, a2, a3, a4)
111 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820552"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 116 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5)
```

AST · строки 116–120

```
117 Инициализирует — : MockClass(a1, a2, a3, a4, a5)
118 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820553"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 124 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6)
```

AST · строки 124–128

```
125 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6)
126 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820554"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 132 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7)
```

AST · строки 132–137

```
133 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7)
135 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820555"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 141 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8)
```

AST · строки 141–146

```
142 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8)
144 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820556"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 150 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9)
```

AST · строки 150–155

```
152 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8, a9)
153 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820557"></a>

## testing::NiceMock::NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 159 · function

```
testing::NiceMock::NiceMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9,const A10 & a10)
```

AST · строки 159–164

```
161 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
162 Вызывает ::testing::Mock::AllowUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820558"></a>

## testing::NiceMock::~NiceMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 166 · function

```
testing::NiceMock::~NiceMock()
```

AST · строки 166–169

```
167 Вызывает ::testing::Mock::UnregisterCallReaction( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820559"></a>

## testing::NiceMock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 172 · prototype

```
testing::NiceMock::GTEST_DISALLOW_COPY_AND_ASSIGN_(NiceMock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820560"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 180 · function

```
testing::NaggyMock::NaggyMock()
```

AST · строки 180–183

```
181 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820561"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 188 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1)
```

AST · строки 188–191

```
188 Инициализирует — : MockClass(a1)
189 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820562"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 193 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2)
```

AST · строки 193–196

```
193 Инициализирует — : MockClass(a1, a2)
194 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820563"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 199 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3)
```

AST · строки 199–202

```
199 Инициализирует — : MockClass(a1, a2, a3)
200 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820564"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 205 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4)
```

AST · строки 205–209

```
206 Инициализирует — : MockClass(a1, a2, a3, a4)
207 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820565"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 212 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5)
```

AST · строки 212–216

```
213 Инициализирует — : MockClass(a1, a2, a3, a4, a5)
214 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820566"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 220 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6)
```

AST · строки 220–224

```
221 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6)
222 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820567"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 228 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7)
```

AST · строки 228–233

```
229 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7)
231 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820568"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 237 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8)
```

AST · строки 237–242

```
238 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8)
240 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820569"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 246 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9)
```

AST · строки 246–251

```
248 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8, a9)
249 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820570"></a>

## testing::NaggyMock::NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 255 · function

```
testing::NaggyMock::NaggyMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9,const A10 & a10)
```

AST · строки 255–260

```
257 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
258 Вызывает ::testing::Mock::WarnUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820571"></a>

## testing::NaggyMock::~NaggyMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 262 · function

```
testing::NaggyMock::~NaggyMock()
```

AST · строки 262–265

```
263 Вызывает ::testing::Mock::UnregisterCallReaction( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820572"></a>

## testing::NaggyMock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 268 · prototype

```
testing::NaggyMock::GTEST_DISALLOW_COPY_AND_ASSIGN_(NaggyMock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820573"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 276 · function

```
testing::StrictMock::StrictMock()
```

AST · строки 276–279

```
277 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820574"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 284 · function

```
testing::StrictMock::StrictMock(const A1 & a1)
```

AST · строки 284–287

```
284 Инициализирует — : MockClass(a1)
285 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820575"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 289 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2)
```

AST · строки 289–292

```
289 Инициализирует — : MockClass(a1, a2)
290 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820576"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 295 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3)
```

AST · строки 295–298

```
295 Инициализирует — : MockClass(a1, a2, a3)
296 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820577"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 301 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4)
```

AST · строки 301–305

```
302 Инициализирует — : MockClass(a1, a2, a3, a4)
303 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820578"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 308 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5)
```

AST · строки 308–312

```
309 Инициализирует — : MockClass(a1, a2, a3, a4, a5)
310 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820579"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 316 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6)
```

AST · строки 316–320

```
317 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6)
318 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820580"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 324 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7)
```

AST · строки 324–329

```
325 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7)
327 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820581"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 333 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8)
```

AST · строки 333–338

```
334 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8)
336 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820582"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 342 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9)
```

AST · строки 342–347

```
344 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8, a9)
345 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820583"></a>

## testing::StrictMock::StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 351 · function

```
testing::StrictMock::StrictMock(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9,const A10 & a10)
```

AST · строки 351–356

```
353 Инициализирует — : MockClass(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
354 Вызывает ::testing::Mock::FailUninterestingCalls( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820584"></a>

## testing::StrictMock::~StrictMock

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 358 · function

```
testing::StrictMock::~StrictMock()
```

AST · строки 358–361

```
359 Вызывает ::testing::Mock::UnregisterCallReaction( internal::ImplicitCast_<MockClass*>(this))
```

<a id="sym-1820585"></a>

## testing::StrictMock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-generated-nice-strict.h, строка 364 · prototype

```
testing::StrictMock::GTEST_DISALLOW_COPY_AND_ASSIGN_(StrictMock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820586"></a>

## testing::StringMatchResultListener::StringMatchResultListener

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 90 · function

```
testing::StringMatchResultListener::StringMatchResultListener()
```

AST · строки 90–90

```
90 Инициализирует — : MatchResultListener(&ss_)
90 Пустое тело функции.
```

<a id="sym-1820587"></a>

## testing::StringMatchResultListener::str

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 93 · function

```
std::string testing::StringMatchResultListener::str() const
```

Возвращает результат ss_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает ss_.str()
```

<a id="sym-1820588"></a>

## testing::StringMatchResultListener::Clear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 96 · function

```
void testing::StringMatchResultListener::Clear()
```

Передаёт управление ss_.str с аргументами "". Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает ss_.str("")
```

<a id="sym-1820589"></a>

## testing::StringMatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 101 · prototype

```
testing::StringMatchResultListener::GTEST_DISALLOW_COPY_AND_ASSIGN_(StringMatchResultListener)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820590"></a>

## testing::internal::MatcherCastImpl::Cast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 121 · function

```
Matcher<T> testing::internal::MatcherCastImpl::Cast(const M & polymorphic_matcher_or_value)
```

Возвращает результат CastImpl с аргументами polymorphic_matcher_or_value, std::is_convertible<M, Matcher<T>>{}, std::is_convertible<M, T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–138

```
135 Возвращает CastImpl(polymorphic_matcher_or_value, std::is_convertible<M, Matcher<T>>{}, std::is_convertible<M, T>{})
```

<a id="sym-1820591"></a>

## testing::internal::MatcherCastImpl::CastImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 142 · function

```
Matcher<T> testing::internal::MatcherCastImpl::CastImpl(const M & polymorphic_matcher_or_value,std::true_type,bool_constant<Ignore>)
```

AST · строки 142–154

```
153 Возвращает polymorphic_matcher_or_value
```

<a id="sym-1820592"></a>

## testing::internal::MatcherCastImpl::CastImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 159 · function

```
Matcher<T> testing::internal::MatcherCastImpl::CastImpl(const M & value,std::false_type,std::true_type)
```

AST · строки 159–163

```
162 Возвращает Matcher<T>(ImplicitCast_<T>(value))
```

<a id="sym-1820593"></a>

## testing::internal::MatcherCastImpl::CastImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 175 · prototype

```
Matcher<T> testing::internal::MatcherCastImpl::CastImpl(const M & value,std::false_type,std::false_type)
```

[Разбор связанной реализации](symbols-1821.md#sym-1820961)

Комментарий исходника

```
M can't be implicitly converted to either Matcher<T> or T. Attempt to use
polymorphic matcher Eq(value) in this case.

Note that we first attempt to perform an implicit cast on the value and
only fall back to the polymorphic Eq() matcher afterwards because the
latter calls bool operator==(const Lhs& lhs, const Rhs& rhs) in the end
which might be undefined even when Rhs is implicitly convertible to Lhs
(e.g. std::pair<const int, int> vs. std::pair<int, int>).

We don't define this method inline as we need the declaration of Eq().
```

<a id="sym-1820594"></a>

## testing::internal::MatcherCastImpl::Cast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 186 · function

```
Matcher<T> testing::internal::MatcherCastImpl::Cast(const Matcher<U> & source_matcher)
```

AST · строки 186–188

```
187 Возвращает Matcher<T>(new Impl(source_matcher))
```

<a id="sym-1820595"></a>

## testing::internal::MatcherCastImpl::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 193 · function

```
testing::internal::MatcherCastImpl::Impl::Impl(const Matcher<U> & source_matcher)
```

AST · строки 193–194

```
194 Инициализирует — : source_matcher_(source_matcher)
194 Пустое тело функции.
```

<a id="sym-1820596"></a>

## testing::internal::MatcherCastImpl::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 197 · function

```
bool testing::internal::MatcherCastImpl::Impl::MatchAndExplain(T x,MatchResultListener * listener) const
```

AST · строки 197–213

```
198 Операция — using FromType = typename std::remove_cv<typename std::remove_pointer< typename std::remove_reference<T>::type>::type>::type;
200 Операция — using ToType = typename std::remove_cv<typename std::remove_pointer< typename std::remove_reference<U>::type>::type>::type;
203 Операция — static_assert( // Do not trigger if only one of them is a pointer. That implies a // regular conversion and not a down_cast. (std::is_pointer<typename std::remove_reference<T>::type>::value != std::is_pointer<typename std::remove_reference<U>::type>::value) || std::is_same<FromType, ToType>::value || !std::is_base_of<FromType, ToType>::value, "Can't implicitly convert from <base> to <derived>");
212 Возвращает source_matcher_.MatchAndExplain(static_cast<U>(x), listener)
```

<a id="sym-1820597"></a>

## testing::internal::MatcherCastImpl::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 215 · function

```
void testing::internal::MatcherCastImpl::Impl::DescribeTo(::std::ostream * os) const
```

Передаёт управление source_matcher_.DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 215–217

```
216 Вызывает source_matcher_.DescribeTo(os)
```

<a id="sym-1820598"></a>

## testing::internal::MatcherCastImpl::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 219 · function

```
void testing::internal::MatcherCastImpl::Impl::DescribeNegationTo(::std::ostream * os) const
```

Передаёт управление source_matcher_.DescribeNegationTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 219–221

```
220 Вызывает source_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820599"></a>

## testing::internal::MatcherCastImpl::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 226 · prototype

```
testing::internal::MatcherCastImpl::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820600"></a>

## testing::internal::MatcherCastImpl::Cast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 235 · function

```
Matcher<T> testing::internal::MatcherCastImpl::Cast(const Matcher<T> & matcher)
```

AST · строки 235–235

```
235 Возвращает matcher
```

<a id="sym-1820601"></a>

## testing::MatcherCast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 245 · function

```
Matcher<T> testing::MatcherCast(const M & matcher)
```

AST · строки 245–247

```
246 Возвращает internal::MatcherCastImpl<T, M>::Cast(matcher)
```

<a id="sym-1820602"></a>

## testing::SafeMatcherCastImpl::Cast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 259 · function

```
Matcher<T> testing::SafeMatcherCastImpl::Cast(const M & polymorphic_matcher_or_value)
```

AST · строки 259–261

```
260 Возвращает internal::MatcherCastImpl<T, M>::Cast(polymorphic_matcher_or_value)
```

<a id="sym-1820603"></a>

## testing::SafeMatcherCastImpl::Cast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 273 · function

```
Matcher<T> testing::SafeMatcherCastImpl::Cast(const Matcher<U> & matcher)
```

AST с фрагментами · строки 273–293

```
275 Вызывает GTEST_COMPILE_ASSERT_((std::is_convertible<T, U>::value), "T must be implicitly convertible to U")
279 Вызывает GTEST_COMPILE_ASSERT_( std::is_reference<T>::value || !std::is_reference<U>::value, cannot_convert_non_reference_arg_to_reference)
284 Операция — typedef GTEST_REMOVE_REFERENCE_AND_CONST_(T) RawT;
285 Операция — typedef GTEST_REMOVE_REFERENCE_AND_CONST_(U) RawU;
286 Объявляет — const bool kTIsOther = GMOCK_KIND_OF_(RawT) == internal::kOther;
287 Объявляет — const bool kUIsOther = GMOCK_KIND_OF_(RawU) == internal::kOther;
288 Вызывает GTEST_COMPILE_ASSERT_( kTIsOther || kUIsOther || (internal::LosslessArithmeticConvertible<RawT, RawU>::value), conversion_of_arithmetic_types_must_be_lossless)
292 Возвращает MatcherCast<T>(matcher)
```

<a id="sym-1820604"></a>

## testing::SafeMatcherCast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 297 · function

```
Matcher<T> testing::SafeMatcherCast(const M & polymorphic_matcher)
```

AST · строки 297–299

```
298 Возвращает SafeMatcherCastImpl<T>::Cast(polymorphic_matcher)
```

<a id="sym-1820605"></a>

## testing::A

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 303 · prototype

```
Matcher<T> testing::A()
```

[Разбор связанной реализации](symbols-1821.md#sym-1820959)

Комментарий исходника

```
A<T>() returns a matcher that matches any value of type T.
```

<a id="sym-1820606"></a>

## testing::internal::PrintIfNotEmpty

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 310 · function

```
void testing::internal::PrintIfNotEmpty(const std::string & explanation,::std::ostream * os)
```

AST · строки 310–315

```
312 Если (explanation != "" && os != nullptr)
313   Операция — *os << ", " << explanation
```

<a id="sym-1820607"></a>

## testing::internal::IsReadableTypeName

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 320 · function

```
bool testing::internal::IsReadableTypeName(const std::string & type_name)
```

AST · строки 320–325

```
323 Возвращает (type_name.length() <= 20 || type_name.find_first_of("<(") == std::string::npos)
```

<a id="sym-1820608"></a>

## testing::internal::MatchPrintAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 333 · function

```
bool testing::internal::MatchPrintAndExplain(Value & value,const Matcher<T> & matcher,MatchResultListener * listener)
```

AST · строки 333–353

```
335 Если (!listener->IsInterested())
338   Возвращает matcher.Matches(value)
341 Объявляет — StringMatchResultListener inner_listener;
342 Объявляет — const bool match = matcher.MatchAndExplain(value, &inner_listener);
344 Вызывает UniversalPrint(value, listener->stream())
345 Ветка препроцессора — #if GTEST_HAS_RTTI
346   Объявляет — const std::string& type_name = GetTypeName<Value>();
347   Если (IsReadableTypeName(type_name))
348     Операция — *listener->stream() << " (of type " << type_name << ")"
350 Вызывает PrintIfNotEmpty(inner_listener.str(), listener->stream())
352 Возвращает match
```

<a id="sym-1820609"></a>

## testing::internal::TuplePrefix::Matches

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 364 · function

```
bool testing::internal::TuplePrefix::Matches(const MatcherTuple & matcher_tuple,const ValueTuple & value_tuple)
```

AST · строки 364–368

```
366 Возвращает TuplePrefix<N - 1>::Matches(matcher_tuple, value_tuple) && std::get<N - 1>(matcher_tuple).Matches(std::get<N - 1>(value_tuple))
```

<a id="sym-1820610"></a>

## testing::internal::TuplePrefix::ExplainMatchFailuresTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 375 · function

```
void testing::internal::TuplePrefix::ExplainMatchFailuresTo(const MatcherTuple & matchers,const ValueTuple & values,::std::ostream * os)
```

AST · строки 375–401

```
379 Вызывает TuplePrefix<N - 1>::ExplainMatchFailuresTo(matchers, values, os)
383 Объявляет — typename std::tuple_element<N - 1, MatcherTuple>::type matcher = std::get<N - 1>(matchers);
385 Операция — typedef typename std::tuple_element<N - 1, ValueTuple>::type Value;
386 Объявляет — const Value& value = std::get<N - 1>(values);
387 Объявляет — StringMatchResultListener listener;
388 Если (!matcher.MatchAndExplain(value, &listener))
389   Операция — *os << "  Expected arg #" << N - 1 << ": "
390   Вызывает std::get<N - 1>(matchers).DescribeTo(os)
391   Операция — *os << "\n           Actual: "
397   Вызывает internal::UniversalPrint(value, os)
398   Вызывает PrintIfNotEmpty(listener.str(), os)
399   Операция — *os << "\n"
```

<a id="sym-1820611"></a>

## testing::internal::TuplePrefix::Matches

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 409 · function

```
bool testing::internal::TuplePrefix::Matches(const MatcherTuple &,const ValueTuple &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 409–412

```
411 Возвращает true
```

<a id="sym-1820612"></a>

## testing::internal::TuplePrefix::ExplainMatchFailuresTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 415 · function

```
void testing::internal::TuplePrefix::ExplainMatchFailuresTo(const MatcherTuple &,const ValueTuple &,::std::ostream *)
```

AST · строки 415–417

```
417 Пустое тело функции.
```

<a id="sym-1820613"></a>

## testing::internal::TupleMatches

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 426 · function

```
bool testing::internal::TupleMatches(const MatcherTuple & matcher_tuple,const ValueTuple & value_tuple)
```

AST · строки 426–435

```
430 Вызывает GTEST_COMPILE_ASSERT_(std::tuple_size<MatcherTuple>::value == std::tuple_size<ValueTuple>::value, matcher_and_value_have_different_numbers_of_fields)
433 Возвращает TuplePrefix<std::tuple_size<ValueTuple>::value>::Matches(matcher_tuple, value_tuple)
```

<a id="sym-1820614"></a>

## testing::internal::ExplainMatchFailureTupleTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 440 · function

```
void testing::internal::ExplainMatchFailureTupleTo(const MatcherTuple & matchers,const ValueTuple & values,::std::ostream * os)
```

AST · строки 440–445

```
443 Вызывает TuplePrefix<std::tuple_size<MatcherTuple>::value>::ExplainMatchFailuresTo( matchers, values, os)
```

<a id="sym-1820615"></a>

## testing::internal::TransformTupleValuesHelper::Run

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 459 · function

```
OutIter testing::internal::TransformTupleValuesHelper::Run(Func f,const Tuple & t,OutIter out)
```

AST · строки 459–461

```
460 Возвращает IterateOverTuple<Tuple, TupleSize::value>()(f, t, out)
```

<a id="sym-1820616"></a>

## testing::internal::TransformTupleValuesHelper::IterateOverTuple::operator () 

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 466 · function

```
OutIter testing::internal::TransformTupleValuesHelper::IterateOverTuple::operator () (Func f,const Tup & t,OutIter out) const
```

AST · строки 466–469

```
467 Записывает в *out++ значение f(::std::get<TupleSize::value - kRemainingSize>(t))
468 Возвращает IterateOverTuple<Tup, kRemainingSize - 1>()(f, t, out)
```

<a id="sym-1820617"></a>

## testing::internal::TransformTupleValuesHelper::IterateOverTuple::operator () 

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 473 · function

```
OutIter testing::internal::TransformTupleValuesHelper::IterateOverTuple::operator () (Func,const Tup &,OutIter out) const
```

AST · строки 473–475

```
474 Возвращает out
```

<a id="sym-1820618"></a>

## testing::internal::TransformTupleValues

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 483 · function

```
OutIter testing::internal::TransformTupleValues(Func f,const Tuple & t,OutIter out)
```

AST · строки 483–485

```
484 Возвращает TransformTupleValuesHelper<Tuple, Func, OutIter>::Run(f, t, out)
```

<a id="sym-1820619"></a>

## testing::internal::AnyMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 491 · function

```
bool testing::internal::AnyMatcherImpl::MatchAndExplain(const T &,MatchResultListener *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 491–494

```
493 Возвращает true
```

<a id="sym-1820620"></a>

## testing::internal::AnyMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 495 · function

```
void testing::internal::AnyMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 495–495

```
495 Операция — *os << "is anything"
```

<a id="sym-1820621"></a>

## testing::internal::AnyMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 496 · function

```
void testing::internal::AnyMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 496–501

```
500 Операция — *os << "never matches"
```

<a id="sym-1820622"></a>

## testing::internal::AnythingMatcher::operator Matcher<T>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 511 · function

```
testing::internal::AnythingMatcher::operator Matcher<T>() const
```

Границы Ctags · строки 511–511

```
511 Возвращает A<T>()
```

<a id="sym-1820623"></a>

## testing::internal::IsNullMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 519 · function

```
bool testing::internal::IsNullMatcher::MatchAndExplain(const Pointer & p,MatchResultListener *) const
```

Результат определяет оператор == для левого операнда p и правого операнда nullptr.

AST · строки 519–522

```
521 Возвращает p == nullptr
```

<a id="sym-1820624"></a>

## testing::internal::IsNullMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 524 · function

```
void testing::internal::IsNullMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 524–524

```
524 Операция — *os << "is NULL"
```

<a id="sym-1820625"></a>

## testing::internal::IsNullMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 525 · function

```
void testing::internal::IsNullMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 525–527

```
526 Операция — *os << "isn't NULL"
```

<a id="sym-1820626"></a>

## testing::internal::NotNullMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 535 · function

```
bool testing::internal::NotNullMatcher::MatchAndExplain(const Pointer & p,MatchResultListener *) const
```

Результат определяет оператор != для левого операнда p и правого операнда nullptr.

AST · строки 535–538

```
537 Возвращает p != nullptr
```

<a id="sym-1820627"></a>

## testing::internal::NotNullMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 540 · function

```
void testing::internal::NotNullMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 540–540

```
540 Операция — *os << "isn't NULL"
```

<a id="sym-1820628"></a>

## testing::internal::NotNullMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 541 · function

```
void testing::internal::NotNullMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 541–543

```
542 Операция — *os << "is NULL"
```

<a id="sym-1820629"></a>

## testing::internal::RefMatcher::RefMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 573 · function

```
testing::internal::RefMatcher::RefMatcher(T & x)
```

AST · строки 573–573

```
573 Инициализирует — : object_(x)
573 Пустое тело функции.
```

<a id="sym-1820630"></a>

## testing::internal::RefMatcher::operator Matcher<Super&>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 576 · function

```
testing::internal::RefMatcher::operator Matcher<Super&>() const
```

Границы Ctags · строки 576–583

```
582 Возвращает MakeMatcher(new Impl<Super>(object_))
```

<a id="sym-1820631"></a>

## testing::internal::RefMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 589 · function

```
testing::internal::RefMatcher::Impl::Impl(Super & x)
```

AST · строки 589–589

```
589 Инициализирует — : object_(x)
589 Пустое тело функции.
```

<a id="sym-1820632"></a>

## testing::internal::RefMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 593 · function

```
bool testing::internal::RefMatcher::Impl::MatchAndExplain(Super & x,MatchResultListener * listener) const
```

AST · строки 593–597

```
595 Операция — *listener << "which is located @" << static_cast<const void*>(&x)
596 Возвращает &x == &object_
```

<a id="sym-1820633"></a>

## testing::internal::RefMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 599 · function

```
void testing::internal::RefMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 599–602

```
600 Операция — *os << "references the variable "
601 Вызывает UniversalPrinter<Super&>::Print(object_, os)
```

<a id="sym-1820634"></a>

## testing::internal::RefMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 604 · function

```
void testing::internal::RefMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 604–607

```
605 Операция — *os << "does not reference the variable "
606 Вызывает UniversalPrinter<Super&>::Print(object_, os)
```

<a id="sym-1820635"></a>

## testing::internal::RefMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 612 · prototype

```
testing::internal::RefMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820636"></a>

## testing::internal::RefMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 617 · prototype

```
testing::internal::RefMatcher::GTEST_DISALLOW_ASSIGN_(RefMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820637"></a>

## testing::internal::CaseInsensitiveCStringEquals

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 621 · function

```
bool testing::internal::CaseInsensitiveCStringEquals(const char * lhs,const char * rhs)
```

Возвращает результат String::CaseInsensitiveCStringEquals с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–623

```
622 Возвращает String::CaseInsensitiveCStringEquals(lhs, rhs)
```

<a id="sym-1820638"></a>

## testing::internal::CaseInsensitiveCStringEquals

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 625 · function

```
bool testing::internal::CaseInsensitiveCStringEquals(const wchar_t * lhs,const wchar_t * rhs)
```

Возвращает результат String::CaseInsensitiveWideCStringEquals с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает String::CaseInsensitiveWideCStringEquals(lhs, rhs)
```

<a id="sym-1820639"></a>

## testing::internal::CaseInsensitiveStringEquals

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 633 · function

```
bool testing::internal::CaseInsensitiveStringEquals(const StringType & s1,const StringType & s2)
```

AST · строки 633–651

```
636 Если (!CaseInsensitiveCStringEquals(s1.c_str(), s2.c_str()))
637   Возвращает false
641 Объявляет — const typename StringType::value_type nul = 0;
642 Объявляет — const size_t i1 = s1.find(nul), i2 = s2.find(nul);
645 Если (i1 == StringType::npos || i2 == StringType::npos)
646   Возвращает i1 == i2
650 Возвращает CaseInsensitiveStringEquals(s1.substr(i1 + 1), s2.substr(i2 + 1))
```

<a id="sym-1820640"></a>

## testing::internal::StrEqualityMatcher::StrEqualityMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 659 · function

```
testing::internal::StrEqualityMatcher::StrEqualityMatcher(const StringType & str,bool expect_eq,bool case_sensitive)
```

AST · строки 659–661

```
661 Инициализирует — : string_(str), expect_eq_(expect_eq), case_sensitive_(case_sensitive)
661 Пустое тело функции.
```

<a id="sym-1820641"></a>

## testing::internal::StrEqualityMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 664 · function

```
bool testing::internal::StrEqualityMatcher::MatchAndExplain(const absl::string_view & s,MatchResultListener * listener) const
```

AST · строки 664–670

```
668 Объявляет — const StringType& str = std::string(s);
669 Возвращает MatchAndExplain(str, listener)
```

<a id="sym-1820642"></a>

## testing::internal::StrEqualityMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 679 · function

```
bool testing::internal::StrEqualityMatcher::MatchAndExplain(CharType * s,MatchResultListener * listener) const
```

AST · строки 679–684

```
680 Если (s == nullptr)
681   Возвращает !expect_eq_
683 Возвращает MatchAndExplain(StringType(s), listener)
```

<a id="sym-1820643"></a>

## testing::internal::StrEqualityMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 691 · function

```
bool testing::internal::StrEqualityMatcher::MatchAndExplain(const MatcheeStringType & s,MatchResultListener *) const
```

AST · строки 691–697

```
693 Объявляет — const StringType& s2(s);
694 Объявляет — const bool eq = case_sensitive_ ? s2 == string_ : CaseInsensitiveStringEquals(s2, string_);
696 Возвращает expect_eq_ == eq
```

<a id="sym-1820644"></a>

## testing::internal::StrEqualityMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 699 · function

```
void testing::internal::StrEqualityMatcher::DescribeTo(::std::ostream * os) const
```

Передаёт управление DescribeToHelper с аргументами expect_eq_, os. Сам вызов записан как отдельная инструкция.

AST · строки 699–701

```
700 Вызывает DescribeToHelper(expect_eq_, os)
```

<a id="sym-1820645"></a>

## testing::internal::StrEqualityMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 703 · function

```
void testing::internal::StrEqualityMatcher::DescribeNegationTo(::std::ostream * os) const
```

Передаёт управление DescribeToHelper с аргументами !expect_eq_, os. Сам вызов записан как отдельная инструкция.

AST · строки 703–705

```
704 Вызывает DescribeToHelper(!expect_eq_, os)
```

<a id="sym-1820646"></a>

## testing::internal::StrEqualityMatcher::DescribeToHelper

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 708 · function

```
void testing::internal::StrEqualityMatcher::DescribeToHelper(bool expect_eq,::std::ostream * os) const
```

AST · строки 708–715

```
709 Операция — *os << (expect_eq ? "is " : "isn't ")
710 Операция — *os << "equal to "
711 Если (!case_sensitive_)
712   Операция — *os << "(ignoring case) "
714 Вызывает UniversalPrint(string_, os)
```

<a id="sym-1820647"></a>

## testing::internal::StrEqualityMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 721 · prototype

```
testing::internal::StrEqualityMatcher::GTEST_DISALLOW_ASSIGN_(StrEqualityMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820648"></a>

## testing::internal::HasSubstrMatcher::HasSubstrMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 730 · function

```
testing::internal::HasSubstrMatcher::HasSubstrMatcher(const StringType & substring)
```

AST · строки 730–731

```
731 Инициализирует — : substring_(substring)
731 Пустое тело функции.
```

<a id="sym-1820649"></a>

## testing::internal::HasSubstrMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 734 · function

```
bool testing::internal::HasSubstrMatcher::MatchAndExplain(const absl::string_view & s,MatchResultListener * listener) const
```

AST · строки 734–740

```
738 Объявляет — const StringType& str = std::string(s);
739 Возвращает MatchAndExplain(str, listener)
```

<a id="sym-1820650"></a>

## testing::internal::HasSubstrMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 749 · function

```
bool testing::internal::HasSubstrMatcher::MatchAndExplain(CharType * s,MatchResultListener * listener) const
```

AST · строки 749–751

```
750 Возвращает s != nullptr && MatchAndExplain(StringType(s), listener)
```

<a id="sym-1820651"></a>

## testing::internal::HasSubstrMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 758 · function

```
bool testing::internal::HasSubstrMatcher::MatchAndExplain(const MatcheeStringType & s,MatchResultListener *) const
```

AST · строки 758–762

```
760 Объявляет — const StringType& s2(s);
761 Возвращает s2.find(substring_) != StringType::npos
```

<a id="sym-1820652"></a>

## testing::internal::HasSubstrMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 765 · function

```
void testing::internal::HasSubstrMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 765–768

```
766 Операция — *os << "has substring "
767 Вызывает UniversalPrint(substring_, os)
```

<a id="sym-1820653"></a>

## testing::internal::HasSubstrMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 770 · function

```
void testing::internal::HasSubstrMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 770–773

```
771 Операция — *os << "has no substring "
772 Вызывает UniversalPrint(substring_, os)
```

<a id="sym-1820654"></a>

## testing::internal::HasSubstrMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 778 · prototype

```
testing::internal::HasSubstrMatcher::GTEST_DISALLOW_ASSIGN_(HasSubstrMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820655"></a>

## testing::internal::StartsWithMatcher::StartsWithMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 787 · function

```
testing::internal::StartsWithMatcher::StartsWithMatcher(const StringType & prefix)
```

AST · строки 787–788

```
787 Инициализирует — : prefix_(prefix)
787 Пустое тело функции.
```

<a id="sym-1820656"></a>

## testing::internal::StartsWithMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 791 · function

```
bool testing::internal::StartsWithMatcher::MatchAndExplain(const absl::string_view & s,MatchResultListener * listener) const
```

AST · строки 791–797

```
795 Объявляет — const StringType& str = std::string(s);
796 Возвращает MatchAndExplain(str, listener)
```

<a id="sym-1820657"></a>

## testing::internal::StartsWithMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 806 · function

```
bool testing::internal::StartsWithMatcher::MatchAndExplain(CharType * s,MatchResultListener * listener) const
```

AST · строки 806–808

```
807 Возвращает s != nullptr && MatchAndExplain(StringType(s), listener)
```

<a id="sym-1820658"></a>

## testing::internal::StartsWithMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 815 · function

```
bool testing::internal::StartsWithMatcher::MatchAndExplain(const MatcheeStringType & s,MatchResultListener *) const
```

AST · строки 815–820

```
817 Объявляет — const StringType& s2(s);
818 Возвращает s2.length() >= prefix_.length() && s2.substr(0, prefix_.length()) == prefix_
```

<a id="sym-1820659"></a>

## testing::internal::StartsWithMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 822 · function

```
void testing::internal::StartsWithMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 822–825

```
823 Операция — *os << "starts with "
824 Вызывает UniversalPrint(prefix_, os)
```

<a id="sym-1820660"></a>

## testing::internal::StartsWithMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 827 · function

```
void testing::internal::StartsWithMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 827–830

```
828 Операция — *os << "doesn't start with "
829 Вызывает UniversalPrint(prefix_, os)
```

<a id="sym-1820661"></a>

## testing::internal::StartsWithMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 835 · prototype

```
testing::internal::StartsWithMatcher::GTEST_DISALLOW_ASSIGN_(StartsWithMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820662"></a>

## testing::internal::EndsWithMatcher::EndsWithMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 844 · function

```
testing::internal::EndsWithMatcher::EndsWithMatcher(const StringType & suffix)
```

AST · строки 844–844

```
844 Инициализирует — : suffix_(suffix)
844 Пустое тело функции.
```

<a id="sym-1820663"></a>

## testing::internal::EndsWithMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 847 · function

```
bool testing::internal::EndsWithMatcher::MatchAndExplain(const absl::string_view & s,MatchResultListener * listener) const
```

AST · строки 847–853

```
851 Объявляет — const StringType& str = std::string(s);
852 Возвращает MatchAndExplain(str, listener)
```

<a id="sym-1820664"></a>

## testing::internal::EndsWithMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 862 · function

```
bool testing::internal::EndsWithMatcher::MatchAndExplain(CharType * s,MatchResultListener * listener) const
```

AST · строки 862–864

```
863 Возвращает s != nullptr && MatchAndExplain(StringType(s), listener)
```

<a id="sym-1820665"></a>

## testing::internal::EndsWithMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 871 · function

```
bool testing::internal::EndsWithMatcher::MatchAndExplain(const MatcheeStringType & s,MatchResultListener *) const
```

AST · строки 871–876

```
873 Объявляет — const StringType& s2(s);
874 Возвращает s2.length() >= suffix_.length() && s2.substr(s2.length() - suffix_.length()) == suffix_
```

<a id="sym-1820666"></a>

## testing::internal::EndsWithMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 878 · function

```
void testing::internal::EndsWithMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 878–881

```
879 Операция — *os << "ends with "
880 Вызывает UniversalPrint(suffix_, os)
```

<a id="sym-1820667"></a>

## testing::internal::EndsWithMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 883 · function

```
void testing::internal::EndsWithMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 883–886

```
884 Операция — *os << "doesn't end with "
885 Вызывает UniversalPrint(suffix_, os)
```

<a id="sym-1820668"></a>

## testing::internal::EndsWithMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 891 · prototype

```
testing::internal::EndsWithMatcher::GTEST_DISALLOW_ASSIGN_(EndsWithMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820669"></a>

## testing::internal::PairMatchBase::operator Matcher<::std::tuple<T1,T2>>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 906 · function

```
testing::internal::PairMatchBase::operator Matcher<::std::tuple<T1,T2>>() const
```

Границы Ctags · строки 906–908

```
907 Возвращает Matcher<::std::tuple<T1, T2>>(new Impl<const ::std::tuple<T1, T2>&>)
```

<a id="sym-1820670"></a>

## testing::internal::PairMatchBase::operator Matcher<const::std::tuple<T1,T2>&>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 910 · function

```
testing::internal::PairMatchBase::operator Matcher<const::std::tuple<T1,T2>&>() const
```

Возвращает результат MakeMatcher с аргументами new Impl<const ::std::tuple<T1, T2>&>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 910–912

```
911 Возвращает MakeMatcher(new Impl<const ::std::tuple<T1, T2>&>)
```

<a id="sym-1820671"></a>

## testing::internal::PairMatchBase::GetDesc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 915 · function

```
::std::ostream & testing::internal::PairMatchBase::GetDesc(::std::ostream & os)
```

Границы Ctags · строки 915–917

```
916 Возвращает os << D::Desc()
```

<a id="sym-1820672"></a>

## testing::internal::PairMatchBase::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 922 · function

```
bool testing::internal::PairMatchBase::Impl::MatchAndExplain(Tuple args,MatchResultListener *) const
```

AST · строки 922–925

```
924 Возвращает Op()(::std::get<0>(args), ::std::get<1>(args))
```

<a id="sym-1820673"></a>

## testing::internal::PairMatchBase::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 926 · function

```
void testing::internal::PairMatchBase::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 926–928

```
927 Операция — *os << "are " << GetDesc
```

<a id="sym-1820674"></a>

## testing::internal::PairMatchBase::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 929 · function

```
void testing::internal::PairMatchBase::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 929–931

```
930 Операция — *os << "aren't " << GetDesc
```

<a id="sym-1820675"></a>

## testing::internal::Eq2Matcher::Desc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 937 · function

```
const char * testing::internal::Eq2Matcher::Desc()
```

AST · строки 937–937

```
937 Возвращает "an equal pair"
```

<a id="sym-1820676"></a>

## testing::internal::Ne2Matcher::Desc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 941 · function

```
const char * testing::internal::Ne2Matcher::Desc()
```

AST · строки 941–941

```
941 Возвращает "an unequal pair"
```

<a id="sym-1820677"></a>

## testing::internal::Lt2Matcher::Desc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 945 · function

```
const char * testing::internal::Lt2Matcher::Desc()
```

AST · строки 945–945

```
945 Возвращает "a pair where the first < the second"
```

<a id="sym-1820678"></a>

## testing::internal::Gt2Matcher::Desc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 949 · function

```
const char * testing::internal::Gt2Matcher::Desc()
```

AST · строки 949–949

```
949 Возвращает "a pair where the first > the second"
```

<a id="sym-1820679"></a>

## testing::internal::Le2Matcher::Desc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 953 · function

```
const char * testing::internal::Le2Matcher::Desc()
```

AST · строки 953–953

```
953 Возвращает "a pair where the first <= the second"
```

<a id="sym-1820680"></a>

## testing::internal::Ge2Matcher::Desc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 957 · function

```
const char * testing::internal::Ge2Matcher::Desc()
```

AST · строки 957–957

```
957 Возвращает "a pair where the first >= the second"
```

<a id="sym-1820681"></a>

## testing::internal::NotMatcherImpl::NotMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 967 · function

```
testing::internal::NotMatcherImpl::NotMatcherImpl(const Matcher<T> & matcher)
```

AST · строки 967–968

```
968 Инициализирует — : matcher_(matcher)
968 Пустое тело функции.
```

<a id="sym-1820682"></a>

## testing::internal::NotMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 970 · function

```
bool testing::internal::NotMatcherImpl::MatchAndExplain(const T & x,MatchResultListener * listener) const
```

AST · строки 970–973

```
972 Возвращает !matcher_.MatchAndExplain(x, listener)
```

<a id="sym-1820683"></a>

## testing::internal::NotMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 975 · function

```
void testing::internal::NotMatcherImpl::DescribeTo(::std::ostream * os) const
```

Передаёт управление matcher_.DescribeNegationTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 975–977

```
976 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820684"></a>

## testing::internal::NotMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 979 · function

```
void testing::internal::NotMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

Передаёт управление matcher_.DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 979–981

```
980 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820685"></a>

## testing::internal::NotMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 986 · prototype

```
testing::internal::NotMatcherImpl::GTEST_DISALLOW_ASSIGN_(NotMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820686"></a>

## testing::internal::NotMatcher::NotMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 994 · function

```
testing::internal::NotMatcher::NotMatcher(InnerMatcher matcher)
```

AST · строки 994–994

```
994 Инициализирует — : matcher_(matcher)
994 Пустое тело функции.
```

<a id="sym-1820687"></a>

## testing::internal::NotMatcher::operator Matcher<T>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 999 · function

```
testing::internal::NotMatcher::operator Matcher<T>() const
```

Границы Ctags · строки 999–1001

```
1000 Возвращает Matcher<T>(new NotMatcherImpl<T>(SafeMatcherCast<T>(matcher_)))
```

<a id="sym-1820688"></a>

## testing::internal::NotMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1006 · prototype

```
testing::internal::NotMatcher::GTEST_DISALLOW_ASSIGN_(NotMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820689"></a>

## testing::internal::AllOfMatcherImpl::AllOfMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1016 · function

```
testing::internal::AllOfMatcherImpl::AllOfMatcherImpl(std::vector<Matcher<T>> matchers)
```

AST · строки 1016–1017

```
1017 Инициализирует — : matchers_(std::move(matchers))
1017 Пустое тело функции.
```

<a id="sym-1820690"></a>

## testing::internal::AllOfMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1019 · function

```
void testing::internal::AllOfMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 1019–1026

```
1020 Операция — *os << "("
1021 Цикл — for (size_t i = 0; i < matchers_.size(); ++i)
1022   Если (i != 0)
1022     Операция — *os << ") and ("
1023   Вызывает matchers_[i].DescribeTo(os)
1025 Операция — *os << ")"
```

<a id="sym-1820691"></a>

## testing::internal::AllOfMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1028 · function

```
void testing::internal::AllOfMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1028–1035

```
1029 Операция — *os << "("
1030 Цикл — for (size_t i = 0; i < matchers_.size(); ++i)
1031   Если (i != 0)
1031     Операция — *os << ") or ("
1032   Вызывает matchers_[i].DescribeNegationTo(os)
1034 Операция — *os << ")"
```

<a id="sym-1820692"></a>

## testing::internal::AllOfMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1037 · function

```
bool testing::internal::AllOfMatcherImpl::MatchAndExplain(const T & x,MatchResultListener * listener) const
```

AST · строки 1037–1064

```
1041 Объявляет — std::string all_match_result;
1043 Цикл — for (size_t i = 0; i < matchers_.size(); ++i)
1044   Объявляет — StringMatchResultListener slistener;
1045   Если (matchers_[i].MatchAndExplain(x, &slistener))
1046     Если (all_match_result.empty())
1047       Записывает в all_match_result значение slistener.str()
1048     Иначе
1049       Объявляет — std::string result = slistener.str();
1050       Если (!result.empty())
1051         Обновляет all_match_result операцией += с ", and "
1052         Обновляет all_match_result операцией += с result
1055   Иначе
1056     Операция — *listener << slistener.str()
1057     Возвращает false
1062 Операция — *listener << all_match_result
1063 Возвращает true
```

<a id="sym-1820693"></a>

## testing::internal::AllOfMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1069 · prototype

```
testing::internal::AllOfMatcherImpl::GTEST_DISALLOW_ASSIGN_(AllOfMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820694"></a>

## testing::internal::VariadicMatcher::VariadicMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1079 · function

```
testing::internal::VariadicMatcher::VariadicMatcher(const Args &...matchers)
```

AST · строки 1079–1082

```
1080 Инициализирует — : matchers_(matchers...)
1081 Операция — static_assert(sizeof...(Args) > 0, "Must have at least one matcher.");
```

<a id="sym-1820695"></a>

## testing::internal::VariadicMatcher::operator Matcher<T>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1088 · function

```
testing::internal::VariadicMatcher::operator Matcher<T>() const
```

Границы Ctags · строки 1088–1092

```
1089 Объявляет — std::vector<Matcher<T> > values;
1090 Вызывает CreateVariadicMatcher<T>(&values, std::integral_constant<size_t, 0>())
1091 Возвращает Matcher<T>(new CombiningMatcher<T>(std::move(values)))
```

<a id="sym-1820696"></a>

## testing::internal::VariadicMatcher::CreateVariadicMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1096 · function

```
void testing::internal::VariadicMatcher::CreateVariadicMatcher(std::vector<Matcher<T>> * values,std::integral_constant<size_t,I>) const
```

AST · строки 1096–1100

```
1098 Вызывает values->push_back(SafeMatcherCast<T>(std::get<I>(matchers_)))
1099 Вызывает CreateVariadicMatcher<T>(values, std::integral_constant<size_t, I + 1>())
```

<a id="sym-1820697"></a>

## testing::internal::VariadicMatcher::CreateVariadicMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1103 · function

```
void testing::internal::VariadicMatcher::CreateVariadicMatcher(std::vector<Matcher<T>> *,std::integral_constant<size_t,sizeof...(Args)>) const
```

AST · строки 1103–1105

```
1105 Пустое тело функции.
```

<a id="sym-1820698"></a>

## testing::internal::VariadicMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1109 · prototype

```
testing::internal::VariadicMatcher::GTEST_DISALLOW_ASSIGN_(VariadicMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820699"></a>

## testing::internal::AnyOfMatcherImpl::AnyOfMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1122 · function

```
testing::internal::AnyOfMatcherImpl::AnyOfMatcherImpl(std::vector<Matcher<T>> matchers)
```

AST · строки 1122–1123

```
1123 Инициализирует — : matchers_(std::move(matchers))
1123 Пустое тело функции.
```

<a id="sym-1820700"></a>

## testing::internal::AnyOfMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1125 · function

```
void testing::internal::AnyOfMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 1125–1132

```
1126 Операция — *os << "("
1127 Цикл — for (size_t i = 0; i < matchers_.size(); ++i)
1128   Если (i != 0)
1128     Операция — *os << ") or ("
1129   Вызывает matchers_[i].DescribeTo(os)
1131 Операция — *os << ")"
```

<a id="sym-1820701"></a>

## testing::internal::AnyOfMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1134 · function

```
void testing::internal::AnyOfMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1134–1141

```
1135 Операция — *os << "("
1136 Цикл — for (size_t i = 0; i < matchers_.size(); ++i)
1137   Если (i != 0)
1137     Операция — *os << ") and ("
1138   Вызывает matchers_[i].DescribeNegationTo(os)
1140 Операция — *os << ")"
```

<a id="sym-1820702"></a>

## testing::internal::AnyOfMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1143 · function

```
bool testing::internal::AnyOfMatcherImpl::MatchAndExplain(const T & x,MatchResultListener * listener) const
```

AST · строки 1143–1170

```
1145 Объявляет — std::string no_match_result;
1149 Цикл — for (size_t i = 0; i < matchers_.size(); ++i)
1150   Объявляет — StringMatchResultListener slistener;
1151   Если (matchers_[i].MatchAndExplain(x, &slistener))
1152     Операция — *listener << slistener.str()
1153     Возвращает true
1154   Иначе
1155     Если (no_match_result.empty())
1156       Записывает в no_match_result значение slistener.str()
1157     Иначе
1158       Объявляет — std::string result = slistener.str();
1159       Если (!result.empty())
1160         Обновляет no_match_result операцией += с ", and "
1161         Обновляет no_match_result операцией += с result
1168 Операция — *listener << no_match_result
1169 Возвращает false
```

<a id="sym-1820703"></a>

## testing::internal::AnyOfMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1175 · prototype

```
testing::internal::AnyOfMatcherImpl::GTEST_DISALLOW_ASSIGN_(AnyOfMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820704"></a>

## testing::internal::SomeOfArrayMatcher::SomeOfArrayMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1189 · function

```
testing::internal::SomeOfArrayMatcher::SomeOfArrayMatcher(Iter first,Iter last)
```

AST · строки 1189–1189

```
1189 Инициализирует — : matchers_(first, last)
1189 Пустое тело функции.
```

<a id="sym-1820705"></a>

## testing::internal::SomeOfArrayMatcher::operator Matcher<U>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1192 · function

```
testing::internal::SomeOfArrayMatcher::operator Matcher<U>() const
```

Границы Ctags · строки 1192–1199

```
1193 Операция — using RawU = typename std::decay<U>::type;
1194 Объявляет — std::vector<Matcher<RawU>> matchers;
1195 Перебор — for (const auto& matcher : matchers_)
1196   Вызывает matchers.push_back(MatcherCast<RawU>(matcher))
1198 Возвращает Matcher<U>(new MatcherImpl<RawU>(std::move(matchers)))
```

<a id="sym-1820706"></a>

## testing::internal::SomeOfArrayMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1204 · prototype

```
testing::internal::SomeOfArrayMatcher::GTEST_DISALLOW_ASSIGN_(SomeOfArrayMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820707"></a>

## testing::internal::TrulyMatcher::TrulyMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1218 · function

```
testing::internal::TrulyMatcher::TrulyMatcher(Predicate pred)
```

AST · строки 1218–1218

```
1218 Инициализирует — : predicate_(pred)
1218 Пустое тело функции.
```

<a id="sym-1820708"></a>

## testing::internal::TrulyMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1225 · function

```
bool testing::internal::TrulyMatcher::MatchAndExplain(T & x,MatchResultListener *) const
```

AST · строки 1225–1236

```
1233 Если (predicate_(x))
1234   Возвращает true
1235 Возвращает false
```

<a id="sym-1820709"></a>

## testing::internal::TrulyMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1238 · function

```
void testing::internal::TrulyMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 1238–1240

```
1239 Операция — *os << "satisfies the given predicate"
```

<a id="sym-1820710"></a>

## testing::internal::TrulyMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1242 · function

```
void testing::internal::TrulyMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1242–1244

```
1243 Операция — *os << "doesn't satisfy the given predicate"
```

<a id="sym-1820711"></a>

## testing::internal::TrulyMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1249 · prototype

```
testing::internal::TrulyMatcher::GTEST_DISALLOW_ASSIGN_(TrulyMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820712"></a>

## testing::internal::MatcherAsPredicate::MatcherAsPredicate

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1257 · function

```
testing::internal::MatcherAsPredicate::MatcherAsPredicate(M matcher)
```

AST · строки 1257–1257

```
1257 Инициализирует — : matcher_(matcher)
1257 Пустое тело функции.
```

<a id="sym-1820713"></a>

## testing::internal::MatcherAsPredicate::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1266 · function

```
bool testing::internal::MatcherAsPredicate::operator ()(const T & x) const
```

AST · строки 1266–1282

```
1281 Возвращает MatcherCast<const T&>(matcher_).Matches(x)
```

<a id="sym-1820714"></a>

## testing::internal::MatcherAsPredicate::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1287 · prototype

```
testing::internal::MatcherAsPredicate::GTEST_DISALLOW_ASSIGN_(MatcherAsPredicate)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820715"></a>

## testing::internal::PredicateFormatterFromMatcher::PredicateFormatterFromMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1295 · function

```
testing::internal::PredicateFormatterFromMatcher::PredicateFormatterFromMatcher(M m)
```

AST · строки 1295–1295

```
1295 Инициализирует — : matcher_(std::move(m))
1295 Пустое тело функции.
```

<a id="sym-1820716"></a>

## testing::internal::PredicateFormatterFromMatcher::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1301 · function

```
AssertionResult testing::internal::PredicateFormatterFromMatcher::operator ()(const char * value_text,const T & x) const
```

AST · строки 1301–1334

```
1313 Объявляет — const Matcher<const T&> matcher = SafeMatcherCast<const T&>(matcher_);
1317 Если (matcher.Matches(x))
1318   Возвращает AssertionSuccess()
1321 Объявляет — ::std::stringstream ss;
1322 Операция — ss << "Value of: " << value_text << "\n" << "Expected: "
1324 Вызывает matcher.DescribeTo(&ss)
1327 Объявляет — StringMatchResultListener listener;
1328 Если (MatchPrintAndExplain(x, matcher, &listener))
1329   Операция — ss << "\n  The matcher failed on the initial attempt; but passed when " "rerun to generate the explanation."
1332 Операция — ss << "\n  Actual: " << listener.str()
1333 Возвращает AssertionFailure() << ss.str()
```

<a id="sym-1820717"></a>

## testing::internal::PredicateFormatterFromMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1339 · prototype

```
testing::internal::PredicateFormatterFromMatcher::GTEST_DISALLOW_ASSIGN_(PredicateFormatterFromMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820718"></a>

## testing::internal::MakePredicateFormatterFromMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1348 · function

```
PredicateFormatterFromMatcher<M> testing::internal::MakePredicateFormatterFromMatcher(M matcher)
```

AST · строки 1348–1350

```
1349 Возвращает PredicateFormatterFromMatcher<M>(std::move(matcher))
```

<a id="sym-1820719"></a>

## testing::internal::FloatingEqMatcher::FloatingEqMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1365 · function

```
testing::internal::FloatingEqMatcher::FloatingEqMatcher(FloatType expected,bool nan_eq_nan)
```

AST · строки 1365–1367

```
1365 Инициализирует — : expected_(expected), nan_eq_nan_(nan_eq_nan), max_abs_error_(-1)
1366 Пустое тело функции.
```

<a id="sym-1820720"></a>

## testing::internal::FloatingEqMatcher::FloatingEqMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1372 · function

```
testing::internal::FloatingEqMatcher::FloatingEqMatcher(FloatType expected,bool nan_eq_nan,FloatType max_abs_error)
```

AST · строки 1372–1379

```
1374 Инициализирует — : expected_(expected), nan_eq_nan_(nan_eq_nan), max_abs_error_(max_abs_error)
1377 Операция — GTEST_CHECK_(max_abs_error >= 0) << ", where max_abs_error is" << max_abs_error
```

<a id="sym-1820721"></a>

## testing::internal::FloatingEqMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1385 · function

```
testing::internal::FloatingEqMatcher::Impl::Impl(FloatType expected,bool nan_eq_nan,FloatType max_abs_error)
```

AST · строки 1385–1388

```
1386 Инициализирует — : expected_(expected), nan_eq_nan_(nan_eq_nan), max_abs_error_(max_abs_error)
1388 Пустое тело функции.
```

<a id="sym-1820722"></a>

## testing::internal::FloatingEqMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1390 · function

```
bool testing::internal::FloatingEqMatcher::Impl::MatchAndExplain(T value,MatchResultListener * listener) const
```

AST · строки 1390–1423

```
1392 Объявляет — const FloatingPoint<FloatType> actual(value), expected(expected_);
1395 Если (actual.is_nan() || expected.is_nan())
1396   Если (actual.is_nan() && expected.is_nan())
1397     Возвращает nan_eq_nan_
1400   Возвращает false
1402 Если (HasMaxAbsError())
1407   Если (value == expected_)
1408     Возвращает true
1411   Объявляет — const FloatType diff = value - expected_;
1412   Если (fabs(diff) <= max_abs_error_)
1413     Возвращает true
1416   Если (listener->IsInterested())
1417     Операция — *listener << "which is " << diff << " from " << expected_
1419   Возвращает false
1420 Иначе
1421   Возвращает actual.AlmostEquals(expected)
```

<a id="sym-1820723"></a>

## testing::internal::FloatingEqMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1425 · function

```
void testing::internal::FloatingEqMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 1425–1444

```
1429 Объявляет — const ::std::streamsize old_precision = os->precision( ::std::numeric_limits<FloatType>::digits10 + 2);
1431 Если (FloatingPoint<FloatType>(expected_).is_nan())
1432   Если (nan_eq_nan_)
1433     Операция — *os << "is NaN"
1434   Иначе
1435     Операция — *os << "never matches"
1437 Иначе
1438   Операция — *os << "is approximately " << expected_
1439   Если (HasMaxAbsError())
1440     Операция — *os << " (absolute error <= " << max_abs_error_ << ")"
1443 Вызывает os->precision(old_precision)
```

<a id="sym-1820724"></a>

## testing::internal::FloatingEqMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1446 · function

```
void testing::internal::FloatingEqMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1446–1464

```
1448 Объявляет — const ::std::streamsize old_precision = os->precision( ::std::numeric_limits<FloatType>::digits10 + 2);
1450 Если (FloatingPoint<FloatType>(expected_).is_nan())
1451   Если (nan_eq_nan_)
1452     Операция — *os << "isn't NaN"
1453   Иначе
1454     Операция — *os << "is anything"
1456 Иначе
1457   Операция — *os << "isn't approximately " << expected_
1458   Если (HasMaxAbsError())
1459     Операция — *os << " (absolute error > " << max_abs_error_ << ")"
1463 Вызывает os->precision(old_precision)
```

<a id="sym-1820725"></a>

## testing::internal::FloatingEqMatcher::Impl::HasMaxAbsError

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1467 · function

```
bool testing::internal::FloatingEqMatcher::Impl::HasMaxAbsError() const
```

Результат определяет оператор >= для левого операнда max_abs_error_ и правого операнда 0.

AST · строки 1467–1469

```
1468 Возвращает max_abs_error_ >= 0
```

<a id="sym-1820726"></a>

## testing::internal::FloatingEqMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1476 · prototype

```
testing::internal::FloatingEqMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820727"></a>

## testing::internal::FloatingEqMatcher::operator Matcher<FloatType>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1485 · function

```
testing::internal::FloatingEqMatcher::operator Matcher<FloatType>() const
```

Границы Ctags · строки 1485–1488

```
1486 Возвращает MakeMatcher( new Impl<FloatType>(expected_, nan_eq_nan_, max_abs_error_))
```

<a id="sym-1820728"></a>

## testing::internal::FloatingEqMatcher::operator Matcher<const FloatType&>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1490 · function

```
testing::internal::FloatingEqMatcher::operator Matcher<const FloatType&>() const
```

Границы Ctags · строки 1490–1493

```
1491 Возвращает MakeMatcher( new Impl<const FloatType&>(expected_, nan_eq_nan_, max_abs_error_))
```

<a id="sym-1820729"></a>

## testing::internal::FloatingEqMatcher::operator Matcher<FloatType&>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1495 · function

```
testing::internal::FloatingEqMatcher::operator Matcher<FloatType&>() const
```

Границы Ctags · строки 1495–1498

```
1496 Возвращает MakeMatcher( new Impl<FloatType&>(expected_, nan_eq_nan_, max_abs_error_))
```

<a id="sym-1820730"></a>

## testing::internal::FloatingEqMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1506 · prototype

```
testing::internal::FloatingEqMatcher::GTEST_DISALLOW_ASSIGN_(FloatingEqMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820731"></a>

## testing::internal::FloatingEq2Matcher::FloatingEq2Matcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1517 · function

```
testing::internal::FloatingEq2Matcher::FloatingEq2Matcher()
```

Передаёт управление Init с аргументами -1, false. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1517

```
1517 Вызывает Init(-1, false)
```

<a id="sym-1820732"></a>

## testing::internal::FloatingEq2Matcher::FloatingEq2Matcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1519 · function

```
testing::internal::FloatingEq2Matcher::FloatingEq2Matcher(bool nan_eq_nan)
```

Передаёт управление Init с аргументами -1, nan_eq_nan. Сам вызов записан как отдельная инструкция.

AST · строки 1519–1519

```
1519 Вызывает Init(-1, nan_eq_nan)
```

<a id="sym-1820733"></a>

## testing::internal::FloatingEq2Matcher::FloatingEq2Matcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1521 · function

```
testing::internal::FloatingEq2Matcher::FloatingEq2Matcher(FloatType max_abs_error)
```

Передаёт управление Init с аргументами max_abs_error, false. Сам вызов записан как отдельная инструкция.

AST · строки 1521–1523

```
1522 Вызывает Init(max_abs_error, false)
```

<a id="sym-1820734"></a>

## testing::internal::FloatingEq2Matcher::FloatingEq2Matcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1525 · function

```
testing::internal::FloatingEq2Matcher::FloatingEq2Matcher(FloatType max_abs_error,bool nan_eq_nan)
```

Передаёт управление Init с аргументами max_abs_error, nan_eq_nan. Сам вызов записан как отдельная инструкция.

AST · строки 1525–1527

```
1526 Вызывает Init(max_abs_error, nan_eq_nan)
```

<a id="sym-1820735"></a>

## testing::internal::FloatingEq2Matcher::operator Matcher<::std::tuple<T1,T2>>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1530 · function

```
testing::internal::FloatingEq2Matcher::operator Matcher<::std::tuple<T1,T2>>() const
```

Границы Ctags · строки 1530–1533

```
1531 Возвращает MakeMatcher( new Impl<::std::tuple<T1, T2>>(max_abs_error_, nan_eq_nan_))
```

<a id="sym-1820736"></a>

## testing::internal::FloatingEq2Matcher::operator Matcher<const::std::tuple<T1,T2>&>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1535 · function

```
testing::internal::FloatingEq2Matcher::operator Matcher<const::std::tuple<T1,T2>&>() const
```

Границы Ctags · строки 1535–1538

```
1536 Возвращает MakeMatcher( new Impl<const ::std::tuple<T1, T2>&>(max_abs_error_, nan_eq_nan_))
```

<a id="sym-1820737"></a>

## testing::internal::FloatingEq2Matcher::GetDesc

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1541 · function

```
::std::ostream & testing::internal::FloatingEq2Matcher::GetDesc(::std::ostream & os)
```

Границы Ctags · строки 1541–1543

```
1542 Возвращает os << "an almost-equal pair"
```

<a id="sym-1820738"></a>

## testing::internal::FloatingEq2Matcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1548 · function

```
testing::internal::FloatingEq2Matcher::Impl::Impl(FloatType max_abs_error,bool nan_eq_nan)
```

AST · строки 1548–1550

```
1548 Инициализирует — : max_abs_error_(max_abs_error), nan_eq_nan_(nan_eq_nan)
1550 Пустое тело функции.
```

<a id="sym-1820739"></a>

## testing::internal::FloatingEq2Matcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1552 · function

```
bool testing::internal::FloatingEq2Matcher::Impl::MatchAndExplain(Tuple args,MatchResultListener * listener) const
```

AST · строки 1552–1564

```
1554 Если (max_abs_error_ == -1)
1555   Объявляет — FloatingEqMatcher<FloatType> fm(::std::get<0>(args), nan_eq_nan_);
1556   Возвращает static_cast<Matcher<FloatType>>(fm).MatchAndExplain( ::std::get<1>(args), listener)
1558 Иначе
1559   Объявляет — FloatingEqMatcher<FloatType> fm(::std::get<0>(args), nan_eq_nan_, max_abs_error_);
1561   Возвращает static_cast<Matcher<FloatType>>(fm).MatchAndExplain( ::std::get<1>(args), listener)
```

<a id="sym-1820740"></a>

## testing::internal::FloatingEq2Matcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1565 · function

```
void testing::internal::FloatingEq2Matcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 1565–1567

```
1566 Операция — *os << "are " << GetDesc
```

<a id="sym-1820741"></a>

## testing::internal::FloatingEq2Matcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1568 · function

```
void testing::internal::FloatingEq2Matcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1568–1570

```
1569 Операция — *os << "aren't " << GetDesc
```

<a id="sym-1820742"></a>

## testing::internal::FloatingEq2Matcher::Init

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1577 · function

```
void testing::internal::FloatingEq2Matcher::Init(FloatType max_abs_error_val,bool nan_eq_nan_val)
```

AST · строки 1577–1580

```
1578 Записывает в max_abs_error_ значение max_abs_error_val
1579 Записывает в nan_eq_nan_ значение nan_eq_nan_val
```

<a id="sym-1820743"></a>

## testing::internal::PointeeMatcher::PointeeMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1590 · function

```
testing::internal::PointeeMatcher::PointeeMatcher(const InnerMatcher & matcher)
```

AST · строки 1590–1590

```
1590 Инициализирует — : matcher_(matcher)
1590 Пустое тело функции.
```

<a id="sym-1820744"></a>

## testing::internal::PointeeMatcher::operator Matcher<Pointer>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1601 · function

```
testing::internal::PointeeMatcher::operator Matcher<Pointer>() const
```

Границы Ctags · строки 1601–1603

```
1602 Возвращает Matcher<Pointer>(new Impl<const Pointer&>(matcher_))
```

<a id="sym-1820745"></a>

## testing::internal::PointeeMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1613 · function

```
testing::internal::PointeeMatcher::Impl::Impl(const InnerMatcher & matcher)
```

AST · строки 1613–1614

```
1614 Инициализирует — : matcher_(MatcherCast<const Pointee&>(matcher))
1614 Пустое тело функции.
```

<a id="sym-1820746"></a>

## testing::internal::PointeeMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1616 · function

```
void testing::internal::PointeeMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 1616–1619

```
1617 Операция — *os << "points to a value that "
1618 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820747"></a>

## testing::internal::PointeeMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1621 · function

```
void testing::internal::PointeeMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1621–1624

```
1622 Операция — *os << "does not point to a value that "
1623 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820748"></a>

## testing::internal::PointeeMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1626 · function

```
bool testing::internal::PointeeMatcher::Impl::MatchAndExplain(Pointer pointer,MatchResultListener * listener) const
```

AST · строки 1626–1632

```
1628 Если (GetRawPointer(pointer) == nullptr)
1628   Возвращает false
1630 Операция — *listener << "which points to "
1631 Возвращает MatchPrintAndExplain(*pointer, matcher_, listener)
```

<a id="sym-1820749"></a>

## testing::internal::PointeeMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1637 · prototype

```
testing::internal::PointeeMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820750"></a>

## testing::internal::PointeeMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1642 · prototype

```
testing::internal::PointeeMatcher::GTEST_DISALLOW_ASSIGN_(PointeeMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820751"></a>

## testing::internal::WhenDynamicCastToMatcherBase::WhenDynamicCastToMatcherBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1655 · function

```
testing::internal::WhenDynamicCastToMatcherBase::WhenDynamicCastToMatcherBase(const Matcher<To> & matcher)
```

AST · строки 1655–1656

```
1656 Инициализирует — : matcher_(matcher)
1656 Пустое тело функции.
```

<a id="sym-1820752"></a>

## testing::internal::WhenDynamicCastToMatcherBase::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1658 · function

```
void testing::internal::WhenDynamicCastToMatcherBase::DescribeTo(::std::ostream * os) const
```

AST · строки 1658–1661

```
1659 Вызывает GetCastTypeDescription(os)
1660 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820753"></a>

## testing::internal::WhenDynamicCastToMatcherBase::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1663 · function

```
void testing::internal::WhenDynamicCastToMatcherBase::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1663–1666

```
1664 Вызывает GetCastTypeDescription(os)
1665 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820754"></a>

## testing::internal::WhenDynamicCastToMatcherBase::GetToName

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1671 · function

```
std::string testing::internal::WhenDynamicCastToMatcherBase::GetToName()
```

AST · строки 1671–1673

```
1672 Возвращает GetTypeName<To>()
```

<a id="sym-1820755"></a>

## testing::internal::WhenDynamicCastToMatcherBase::GetCastTypeDescription

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1676 · function

```
void testing::internal::WhenDynamicCastToMatcherBase::GetCastTypeDescription(::std::ostream * os)
```

AST · строки 1676–1678

```
1677 Операция — *os << "when dynamic_cast to " << GetToName() << ", "
```

<a id="sym-1820756"></a>

## testing::internal::WhenDynamicCastToMatcherBase::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1680 · prototype

```
testing::internal::WhenDynamicCastToMatcherBase::GTEST_DISALLOW_ASSIGN_(WhenDynamicCastToMatcherBase)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820757"></a>

## testing::internal::WhenDynamicCastToMatcher::WhenDynamicCastToMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1688 · function

```
testing::internal::WhenDynamicCastToMatcher::WhenDynamicCastToMatcher(const Matcher<To> & matcher)
```

AST · строки 1688–1689

```
1689 Инициализирует — : WhenDynamicCastToMatcherBase<To>(matcher)
1689 Пустое тело функции.
```

<a id="sym-1820758"></a>

## testing::internal::WhenDynamicCastToMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1692 · function

```
bool testing::internal::WhenDynamicCastToMatcher::MatchAndExplain(From from,MatchResultListener * listener) const
```

AST · строки 1692–1695

```
1693 Объявляет — To to = dynamic_cast<To>(from);
1694 Возвращает MatchPrintAndExplain(to, this->matcher_, listener)
```

<a id="sym-1820759"></a>

## testing::internal::WhenDynamicCastToMatcher::WhenDynamicCastToMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1703 · function

```
testing::internal::WhenDynamicCastToMatcher::WhenDynamicCastToMatcher(const Matcher<To &> & matcher)
```

AST · строки 1703–1704

```
1704 Инициализирует — : WhenDynamicCastToMatcherBase<To&>(matcher)
1704 Пустое тело функции.
```

<a id="sym-1820760"></a>

## testing::internal::WhenDynamicCastToMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1707 · function

```
bool testing::internal::WhenDynamicCastToMatcher::MatchAndExplain(From & from,MatchResultListener * listener) const
```

AST · строки 1707–1715

```
1709 Объявляет — To* to = dynamic_cast<To*>(&from);
1710 Если (to == nullptr)
1711   Операция — *listener << "which cannot be dynamic_cast to " << this->GetToName()
1712   Возвращает false
1714 Возвращает MatchPrintAndExplain(*to, this->matcher_, listener)
```

<a id="sym-1820761"></a>

## testing::internal::FieldMatcher::FieldMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1724 · function

```
testing::internal::FieldMatcher::FieldMatcher(FieldType Class::* field,const Matcher<const FieldType &> & matcher)
```

AST · строки 1724–1726

```
1726 Инициализирует — : field_(field), matcher_(matcher), whose_field_("whose given field ")
1726 Пустое тело функции.
```

<a id="sym-1820762"></a>

## testing::internal::FieldMatcher::FieldMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1728 · function

```
testing::internal::FieldMatcher::FieldMatcher(const std::string & field_name,FieldType Class::* field,const Matcher<const FieldType &> & matcher)
```

AST · строки 1728–1732

```
1730 Инициализирует — : field_(field), matcher_(matcher), whose_field_("whose field `" + field_name + "` ")
1732 Пустое тело функции.
```

<a id="sym-1820763"></a>

## testing::internal::FieldMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1734 · function

```
void testing::internal::FieldMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 1734–1737

```
1735 Операция — *os << "is an object " << whose_field_
1736 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820764"></a>

## testing::internal::FieldMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1739 · function

```
void testing::internal::FieldMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1739–1742

```
1740 Операция — *os << "is an object " << whose_field_
1741 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820765"></a>

## testing::internal::FieldMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1745 · function

```
bool testing::internal::FieldMatcher::MatchAndExplain(const T & value,MatchResultListener * listener) const
```

AST с фрагментами · строки 1745–1751

```
1748 Возвращает MatchAndExplainImpl( typename std::is_pointer<typename std::remove_const<T>::type>::type(), value, listener)
```

<a id="sym-1820766"></a>

## testing::internal::FieldMatcher::MatchAndExplainImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1754 · function

```
bool testing::internal::FieldMatcher::MatchAndExplainImpl(std::false_type,const Class & obj,MatchResultListener * listener) const
```

AST · строки 1754–1759

```
1757 Операция — *listener << whose_field_ << "is "
1758 Возвращает MatchPrintAndExplain(obj.*field_, matcher_, listener)
```

<a id="sym-1820767"></a>

## testing::internal::FieldMatcher::MatchAndExplainImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1761 · function

```
bool testing::internal::FieldMatcher::MatchAndExplainImpl(std::true_type,const Class * p,MatchResultListener * listener) const
```

AST · строки 1761–1770

```
1763 Если (p == nullptr)
1763   Возвращает false
1765 Операция — *listener << "which points to an object "
1769 Возвращает MatchAndExplainImpl(std::false_type(), *p, listener)
```

<a id="sym-1820768"></a>

## testing::internal::FieldMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1779 · prototype

```
testing::internal::FieldMatcher::GTEST_DISALLOW_ASSIGN_(FieldMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820769"></a>

## testing::internal::PropertyMatcher::PropertyMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1792 · function

```
testing::internal::PropertyMatcher::PropertyMatcher(Property property,const Matcher<RefToConstProperty> & matcher)
```

AST · строки 1792–1795

```
1793 Инициализирует — : property_(property), matcher_(matcher), whose_property_("whose given property ")
1795 Пустое тело функции.
```

<a id="sym-1820770"></a>

## testing::internal::PropertyMatcher::PropertyMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1797 · function

```
testing::internal::PropertyMatcher::PropertyMatcher(const std::string & property_name,Property property,const Matcher<RefToConstProperty> & matcher)
```

AST · строки 1797–1801

```
1799 Инициализирует — : property_(property), matcher_(matcher), whose_property_("whose property `" + property_name + "` ")
1801 Пустое тело функции.
```

<a id="sym-1820771"></a>

## testing::internal::PropertyMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1803 · function

```
void testing::internal::PropertyMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 1803–1806

```
1804 Операция — *os << "is an object " << whose_property_
1805 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820772"></a>

## testing::internal::PropertyMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1808 · function

```
void testing::internal::PropertyMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1808–1811

```
1809 Операция — *os << "is an object " << whose_property_
1810 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820773"></a>

## testing::internal::PropertyMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1814 · function

```
bool testing::internal::PropertyMatcher::MatchAndExplain(const T & value,MatchResultListener * listener) const
```

AST с фрагментами · строки 1814–1818

```
1815 Возвращает MatchAndExplainImpl( typename std::is_pointer<typename std::remove_const<T>::type>::type(), value, listener)
```

<a id="sym-1820774"></a>

## testing::internal::PropertyMatcher::MatchAndExplainImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1821 · function

```
bool testing::internal::PropertyMatcher::MatchAndExplainImpl(std::false_type,const Class & obj,MatchResultListener * listener) const
```

AST · строки 1821–1829

```
1824 Операция — *listener << whose_property_ << "is "
1827 Объявляет — RefToConstProperty result = (obj.*property_)();
1828 Возвращает MatchPrintAndExplain(result, matcher_, listener)
```

<a id="sym-1820775"></a>

## testing::internal::PropertyMatcher::MatchAndExplainImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1831 · function

```
bool testing::internal::PropertyMatcher::MatchAndExplainImpl(std::true_type,const Class * p,MatchResultListener * listener) const
```

AST · строки 1831–1840

```
1833 Если (p == nullptr)
1833   Возвращает false
1835 Операция — *listener << "which points to an object "
1839 Возвращает MatchAndExplainImpl(std::false_type(), *p, listener)
```

<a id="sym-1820776"></a>

## testing::internal::PropertyMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1849 · prototype

```
testing::internal::PropertyMatcher::GTEST_DISALLOW_ASSIGN_(PropertyMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820777"></a>

## testing::internal::CallableTraits::CheckIsValid

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1858 · function

```
void testing::internal::CallableTraits::CheckIsValid(Functor)
```

AST · строки 1858–1858

```
1858 Пустое тело функции.
```

<a id="sym-1820778"></a>

## testing::internal::CallableTraits::Invoke

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1861 · function

```
decltype(f (arg)) testing::internal::CallableTraits::Invoke(Functor f,const T & arg)
```

Возвращает результат f с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1861–1863

```
1862 Возвращает f(arg)
```

<a id="sym-1820779"></a>

## testing::internal::CallableTraits::CheckIsValid

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1872 · function

```
void testing::internal::CallableTraits::CheckIsValid(ResType (* f)(ArgType))
```

AST · строки 1872–1875

```
1873 Операция — GTEST_CHECK_(f != nullptr) << "NULL function pointer is passed into ResultOf()."
```

<a id="sym-1820780"></a>

## testing::internal::CallableTraits::Invoke

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1877 · function

```
ResType testing::internal::CallableTraits::Invoke(ResType (* f)(ArgType),T arg)
```

AST · строки 1877–1879

```
1878 Возвращает (*f)(arg)
```

<a id="sym-1820781"></a>

## testing::internal::ResultOfMatcher::ResultOfMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1887 · function

```
testing::internal::ResultOfMatcher::ResultOfMatcher(Callable callable,InnerMatcher matcher)
```

AST · строки 1887–1890

```
1888 Инициализирует — : callable_(std::move(callable)), matcher_(std::move(matcher))
1889 Вызывает CallableTraits<Callable>::CheckIsValid(callable_)
```

<a id="sym-1820782"></a>

## testing::internal::ResultOfMatcher::operator Matcher<T>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1893 · function

```
testing::internal::ResultOfMatcher::operator Matcher<T>() const
```

Границы Ctags · строки 1893–1895

```
1894 Возвращает Matcher<T>(new Impl<const T&>(callable_, matcher_))
```

<a id="sym-1820783"></a>

## testing::internal::ResultOfMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1907 · function

```
testing::internal::ResultOfMatcher::Impl::Impl(const CallableStorageType & callable,const M & matcher)
```

AST · строки 1907–1908

```
1908 Инициализирует — : callable_(callable), matcher_(MatcherCast<ResultType>(matcher))
1908 Пустое тело функции.
```

<a id="sym-1820784"></a>

## testing::internal::ResultOfMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1910 · function

```
void testing::internal::ResultOfMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 1910–1913

```
1911 Операция — *os << "is mapped by the given callable to a value that "
1912 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820785"></a>

## testing::internal::ResultOfMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1915 · function

```
void testing::internal::ResultOfMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1915–1918

```
1916 Операция — *os << "is mapped by the given callable to a value that "
1917 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820786"></a>

## testing::internal::ResultOfMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1920 · function

```
bool testing::internal::ResultOfMatcher::Impl::MatchAndExplain(T obj,MatchResultListener * listener) const
```

AST · строки 1920–1929

```
1921 Операция — *listener << "which is mapped by the given callable to "
1926 Объявляет — ResultType result = CallableTraits<Callable>::template Invoke<T>(callable_, obj);
1928 Возвращает MatchPrintAndExplain(result, matcher_, listener)
```

<a id="sym-1820787"></a>

## testing::internal::ResultOfMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1940 · prototype

```
testing::internal::ResultOfMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820788"></a>

## testing::internal::ResultOfMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1946 · prototype

```
testing::internal::ResultOfMatcher::GTEST_DISALLOW_ASSIGN_(ResultOfMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820789"></a>

## testing::internal::SizeIsMatcher::SizeIsMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1953 · function

```
testing::internal::SizeIsMatcher::SizeIsMatcher(const SizeMatcher & size_matcher)
```

AST · строки 1953–1955

```
1954 Инициализирует — : size_matcher_(size_matcher)
1954 Пустое тело функции.
```

<a id="sym-1820790"></a>

## testing::internal::SizeIsMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1958 · function

```
testing::internal::SizeIsMatcher::operator Matcher<Container>() const
```

Границы Ctags · строки 1958–1960

```
1959 Возвращает Matcher<Container>(new Impl<const Container&>(size_matcher_))
```

<a id="sym-1820791"></a>

## testing::internal::SizeIsMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1966 · function

```
testing::internal::SizeIsMatcher::Impl::Impl(const SizeMatcher & size_matcher)
```

AST · строки 1966–1967

```
1967 Инициализирует — : size_matcher_(MatcherCast<SizeType>(size_matcher))
1967 Пустое тело функции.
```

<a id="sym-1820792"></a>

## testing::internal::SizeIsMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1969 · function

```
void testing::internal::SizeIsMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 1969–1972

```
1970 Операция — *os << "size "
1971 Вызывает size_matcher_.DescribeTo(os)
```

<a id="sym-1820793"></a>

## testing::internal::SizeIsMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1973 · function

```
void testing::internal::SizeIsMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 1973–1976

```
1974 Операция — *os << "size "
1975 Вызывает size_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820794"></a>

## testing::internal::SizeIsMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1978 · function

```
bool testing::internal::SizeIsMatcher::Impl::MatchAndExplain(Container container,MatchResultListener * listener) const
```

AST · строки 1978–1987

```
1980 Объявляет — SizeType size = container.size();
1981 Объявляет — StringMatchResultListener size_listener;
1982 Объявляет — const bool result = size_matcher_.MatchAndExplain(size, &size_listener);
1983 Операция — *listener << "whose size " << size << (result ? " matches" : " doesn't match")
1985 Вызывает PrintIfNotEmpty(size_listener.str(), listener->stream())
1986 Возвращает result
```

<a id="sym-1820795"></a>

## testing::internal::SizeIsMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1991 · prototype

```
testing::internal::SizeIsMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820796"></a>

## testing::internal::SizeIsMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 1996 · prototype

```
testing::internal::SizeIsMatcher::GTEST_DISALLOW_ASSIGN_(SizeIsMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820797"></a>

## testing::internal::BeginEndDistanceIsMatcher::BeginEndDistanceIsMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2004 · function

```
testing::internal::BeginEndDistanceIsMatcher::BeginEndDistanceIsMatcher(const DistanceMatcher & distance_matcher)
```

AST · строки 2004–2005

```
2005 Инициализирует — : distance_matcher_(distance_matcher)
2005 Пустое тело функции.
```

<a id="sym-1820798"></a>

## testing::internal::BeginEndDistanceIsMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2008 · function

```
testing::internal::BeginEndDistanceIsMatcher::operator Matcher<Container>() const
```

Границы Ctags · строки 2008–2010

```
2009 Возвращает Matcher<Container>(new Impl<const Container&>(distance_matcher_))
```

<a id="sym-1820799"></a>

## testing::internal::BeginEndDistanceIsMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2020 · function

```
testing::internal::BeginEndDistanceIsMatcher::Impl::Impl(const DistanceMatcher & distance_matcher)
```

AST · строки 2020–2021

```
2021 Инициализирует — : distance_matcher_(MatcherCast<DistanceType>(distance_matcher))
2021 Пустое тело функции.
```

<a id="sym-1820800"></a>

## testing::internal::BeginEndDistanceIsMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2023 · function

```
void testing::internal::BeginEndDistanceIsMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 2023–2026

```
2024 Операция — *os << "distance between begin() and end() "
2025 Вызывает distance_matcher_.DescribeTo(os)
```

<a id="sym-1820801"></a>

## testing::internal::BeginEndDistanceIsMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2027 · function

```
void testing::internal::BeginEndDistanceIsMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2027–2030

```
2028 Операция — *os << "distance between begin() and end() "
2029 Вызывает distance_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820802"></a>

## testing::internal::BeginEndDistanceIsMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2032 · function

```
bool testing::internal::BeginEndDistanceIsMatcher::Impl::MatchAndExplain(Container container,MatchResultListener * listener) const
```

AST · строки 2032–2044

```
2034 Объявляет — using std::begin;
2035 Объявляет — using std::end;
2036 Объявляет — DistanceType distance = std::distance(begin(container), end(container));
2037 Объявляет — StringMatchResultListener distance_listener;
2038 Объявляет — const bool result = distance_matcher_.MatchAndExplain(distance, &distance_listener);
2040 Операция — *listener << "whose distance between begin() and end() " << distance << (result ? " matches" : " doesn't match")
2042 Вызывает PrintIfNotEmpty(distance_listener.str(), listener->stream())
2043 Возвращает result
```

<a id="sym-1820803"></a>

## testing::internal::BeginEndDistanceIsMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2048 · prototype

```
testing::internal::BeginEndDistanceIsMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820804"></a>

## testing::internal::BeginEndDistanceIsMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2053 · prototype

```
testing::internal::BeginEndDistanceIsMatcher::GTEST_DISALLOW_ASSIGN_(BeginEndDistanceIsMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820805"></a>

## testing::internal::ContainerEqMatcher::ContainerEqMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2080 · function

```
testing::internal::ContainerEqMatcher::ContainerEqMatcher(const Container & expected)
```

AST · строки 2080–2081

```
2081 Инициализирует — : expected_(View::Copy(expected))
2081 Пустое тело функции.
```

<a id="sym-1820806"></a>

## testing::internal::ContainerEqMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2083 · function

```
void testing::internal::ContainerEqMatcher::DescribeTo(::std::ostream * os) const
```

AST · строки 2083–2086

```
2084 Операция — *os << "equals "
2085 Вызывает UniversalPrint(expected_, os)
```

<a id="sym-1820807"></a>

## testing::internal::ContainerEqMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2087 · function

```
void testing::internal::ContainerEqMatcher::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2087–2090

```
2088 Операция — *os << "does not equal "
2089 Вызывает UniversalPrint(expected_, os)
```

<a id="sym-1820808"></a>

## testing::internal::ContainerEqMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2093 · function

```
bool testing::internal::ContainerEqMatcher::MatchAndExplain(const LhsContainer & lhs,MatchResultListener * listener) const
```

AST · строки 2093–2142

```
2095 Операция — typedef internal::StlContainerView< typename std::remove_const<LhsContainer>::type> LhsView;
2098 Операция — typedef typename LhsView::type LhsStlContainer;
2099 Объявляет — StlContainerReference lhs_stl_container = LhsView::ConstReference(lhs);
2100 Если (lhs_stl_container == expected_)
2101   Возвращает true
2103 Объявляет — ::std::ostream* const os = listener->stream();
2104 Если (os != nullptr)
2106   Объявляет — bool printed_header = false;
2107   Цикл — for (typename LhsStlContainer::const_iterator it = lhs_stl_container.begin(); it != lhs_stl_container.end(); ++it)
2110     Если (internal::ArrayAwareFind(expected_.begin(), expected_.end(), *it) == expected_.end())
2112       Если (printed_header)
2113         Операция — *os << ", "
2114       Иначе
2115         Операция — *os << "which has these unexpected elements: "
2116         Записывает в printed_header значение true
2118       Вызывает UniversalPrint(*it, os)
2123   Объявляет — bool printed_header2 = false;
2124   Цикл — for (typename StlContainer::const_iterator it = expected_.begin(); it != expected_.end(); ++it)
2126     Если (internal::ArrayAwareFind( lhs_stl_container.begin(), lhs_stl_container.end(), *it) == lhs_stl_container.end())
2129       Если (printed_header2)
2130         Операция — *os << ", "
2131       Иначе
2132         Операция — *os << (printed_header ? ",\nand" : "which") << " doesn't have these expected elements: "
2134         Записывает в printed_header2 значение true
2136       Вызывает UniversalPrint(*it, os)
2141 Возвращает false
```

<a id="sym-1820809"></a>

## testing::internal::ContainerEqMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2147 · prototype

```
testing::internal::ContainerEqMatcher::GTEST_DISALLOW_ASSIGN_(ContainerEqMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820810"></a>

## testing::internal::LessComparator::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2153 · function

```
bool testing::internal::LessComparator::operator ()(const T & lhs,const U & rhs) const
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 2153–2153

```
2153 Возвращает lhs < rhs
```

<a id="sym-1820811"></a>

## testing::internal::WhenSortedByMatcher::WhenSortedByMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2160 · function

```
testing::internal::WhenSortedByMatcher::WhenSortedByMatcher(const Comparator & comparator,const ContainerMatcher & matcher)
```

AST · строки 2160–2162

```
2162 Инициализирует — : comparator_(comparator), matcher_(matcher)
2162 Пустое тело функции.
```

<a id="sym-1820812"></a>

## testing::internal::WhenSortedByMatcher::operator Matcher<LhsContainer>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2165 · function

```
testing::internal::WhenSortedByMatcher::operator Matcher<LhsContainer>() const
```

Границы Ctags · строки 2165–2167

```
2166 Возвращает MakeMatcher(new Impl<LhsContainer>(comparator_, matcher_))
```

<a id="sym-1820813"></a>

## testing::internal::WhenSortedByMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2181 · function

```
testing::internal::WhenSortedByMatcher::Impl::Impl(const Comparator & comparator,const ContainerMatcher & matcher)
```

AST · строки 2181–2182

```
2182 Инициализирует — : comparator_(comparator), matcher_(matcher)
2182 Пустое тело функции.
```

<a id="sym-1820814"></a>

## testing::internal::WhenSortedByMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2184 · function

```
void testing::internal::WhenSortedByMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 2184–2187

```
2185 Операция — *os << "(when sorted) "
2186 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820815"></a>

## testing::internal::WhenSortedByMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2189 · function

```
void testing::internal::WhenSortedByMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2189–2192

```
2190 Операция — *os << "(when sorted) "
2191 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820816"></a>

## testing::internal::WhenSortedByMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2194 · function

```
bool testing::internal::WhenSortedByMatcher::Impl::MatchAndExplain(LhsContainer lhs,MatchResultListener * listener) const
```

AST · строки 2194–2217

```
2196 Объявляет — LhsStlContainerReference lhs_stl_container = LhsView::ConstReference(lhs);
2197 Объявляет — ::std::vector<LhsValue> sorted_container(lhs_stl_container.begin(), lhs_stl_container.end());
2199 Вызывает ::std::sort( sorted_container.begin(), sorted_container.end(), comparator_)
2202 Если (!listener->IsInterested())
2205   Возвращает matcher_.Matches(sorted_container)
2208 Операция — *listener << "which is "
2209 Вызывает UniversalPrint(sorted_container, listener->stream())
2210 Операция — *listener << " when sorted"
2212 Объявляет — StringMatchResultListener inner_listener;
2213 Объявляет — const bool match = matcher_.MatchAndExplain(sorted_container, &inner_listener);
2215 Вызывает PrintIfNotEmpty(inner_listener.str(), listener->stream())
2216 Возвращает match
```

<a id="sym-1820817"></a>

## testing::internal::WhenSortedByMatcher::Impl::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2223 · prototype

```
testing::internal::WhenSortedByMatcher::Impl::GTEST_DISALLOW_COPY_AND_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1820818"></a>

## testing::internal::WhenSortedByMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2230 · prototype

```
testing::internal::WhenSortedByMatcher::GTEST_DISALLOW_ASSIGN_(WhenSortedByMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820819"></a>

## testing::internal::PointwiseMatcher::PointwiseMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2255 · function

```
testing::internal::PointwiseMatcher::PointwiseMatcher(const TupleMatcher & tuple_matcher,const RhsContainer & rhs)
```

AST · строки 2255–2256

```
2256 Инициализирует — : tuple_matcher_(tuple_matcher), rhs_(RhsView::Copy(rhs))
2256 Пустое тело функции.
```

<a id="sym-1820820"></a>

## testing::internal::PointwiseMatcher::operator Matcher<LhsContainer>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2259 · function

```
testing::internal::PointwiseMatcher::operator Matcher<LhsContainer>() const
```

Границы Ctags · строки 2259–2266

```
2260 Вызывает GTEST_COMPILE_ASSERT_( !IsHashTable<GTEST_REMOVE_REFERENCE_AND_CONST_(LhsContainer)>::value, use_UnorderedPointwise_with_hash_tables)
2264 Возвращает Matcher<LhsContainer>( new Impl<const LhsContainer&>(tuple_matcher_, rhs_))
```

<a id="sym-1820821"></a>

## testing::internal::PointwiseMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2282 · function

```
testing::internal::PointwiseMatcher::Impl::Impl(const TupleMatcher & tuple_matcher,const RhsStlContainer & rhs)
```

AST · строки 2282–2285

```
2284 Инициализирует — : mono_tuple_matcher_(SafeMatcherCast<InnerMatcherArg>(tuple_matcher)), rhs_(rhs)
2285 Пустое тело функции.
```

<a id="sym-1820822"></a>

## testing::internal::PointwiseMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2287 · function

```
void testing::internal::PointwiseMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 2287–2293

```
2288 Операция — *os << "contains " << rhs_.size() << " values, where each value and its corresponding value in "
2290 Вызывает UniversalPrinter<RhsStlContainer>::Print(rhs_, os)
2291 Операция — *os << " "
2292 Вызывает mono_tuple_matcher_.DescribeTo(os)
```

<a id="sym-1820823"></a>

## testing::internal::PointwiseMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2294 · function

```
void testing::internal::PointwiseMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2294–2301

```
2295 Операция — *os << "doesn't contain exactly " << rhs_.size() << " values, or contains a value x at some index i" << " where x and the i-th value of "
2298 Вызывает UniversalPrint(rhs_, os)
2299 Операция — *os << " "
2300 Вызывает mono_tuple_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820824"></a>

## testing::internal::PointwiseMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2303 · function

```
bool testing::internal::PointwiseMatcher::Impl::MatchAndExplain(LhsContainer lhs,MatchResultListener * listener) const
```

AST · строки 2303–2341

```
2305 Объявляет — LhsStlContainerReference lhs_stl_container = LhsView::ConstReference(lhs);
2306 Объявляет — const size_t actual_size = lhs_stl_container.size();
2307 Если (actual_size != rhs_.size())
2308   Операция — *listener << "which contains " << actual_size << " values"
2309   Возвращает false
2312 Объявляет — typename LhsStlContainer::const_iterator left = lhs_stl_container.begin();
2313 Объявляет — typename RhsStlContainer::const_iterator right = rhs_.begin();
2314 Цикл — for (size_t i = 0; i != actual_size; ++i, ++left, ++right)
2315   Если (listener->IsInterested())
2316     Объявляет — StringMatchResultListener inner_listener;
2320     Если (!mono_tuple_matcher_.MatchAndExplain( InnerMatcherArg(ImplicitCast_<const LhsValue&>(*left), ImplicitCast_<const RhsValue&>(*right)), &inner_listener))
2324       Операция — *listener << "where the value pair ("
2325       Вызывает UniversalPrint(*left, listener->stream())
2326       Операция — *listener << ", "
2327       Вызывает UniversalPrint(*right, listener->stream())
2328       Операция — *listener << ") at index #" << i << " don't match"
2329       Вызывает PrintIfNotEmpty(inner_listener.str(), listener->stream())
2330       Возвращает false
2332   Иначе
2333     Если (!mono_tuple_matcher_.Matches( InnerMatcherArg(ImplicitCast_<const LhsValue&>(*left), ImplicitCast_<const RhsValue&>(*right))))
2336       Возвращает false
2340 Возвращает true
```

<a id="sym-1820825"></a>

## testing::internal::PointwiseMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2347 · prototype

```
testing::internal::PointwiseMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820826"></a>

## testing::internal::PointwiseMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2354 · prototype

```
testing::internal::PointwiseMatcher::GTEST_DISALLOW_ASSIGN_(PointwiseMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820827"></a>

## testing::internal::QuantifierMatcherImpl::QuantifierMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2368 · function

```
testing::internal::QuantifierMatcherImpl::QuantifierMatcherImpl(InnerMatcher inner_matcher)
```

AST · строки 2368–2370

```
2369 Инициализирует — : inner_matcher_( testing::SafeMatcherCast<const Element&>(inner_matcher))
2370 Пустое тело функции.
```

<a id="sym-1820828"></a>

## testing::internal::QuantifierMatcherImpl::MatchAndExplainImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2375 · function

```
bool testing::internal::QuantifierMatcherImpl::MatchAndExplainImpl(bool all_elements_should_match,Container container,MatchResultListener * listener) const
```

AST · строки 2375–2393

```
2378 Объявляет — StlContainerReference stl_container = View::ConstReference(container);
2379 Объявляет — size_t i = 0;
2380 Цикл — for (typename StlContainer::const_iterator it = stl_container.begin(); it != stl_container.end(); ++it, ++i)
2382   Объявляет — StringMatchResultListener inner_listener;
2383   Объявляет — const bool matches = inner_matcher_.MatchAndExplain(*it, &inner_listener);
2385   Если (matches != all_elements_should_match)
2386     Операция — *listener << "whose element #" << i << (matches ? " matches" : " doesn't match")
2388     Вызывает PrintIfNotEmpty(inner_listener.str(), listener->stream())
2389     Возвращает !all_elements_should_match
2392 Возвращает all_elements_should_match
```

<a id="sym-1820829"></a>

## testing::internal::QuantifierMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2398 · prototype

```
testing::internal::QuantifierMatcherImpl::GTEST_DISALLOW_ASSIGN_(QuantifierMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820830"></a>

## testing::internal::ContainsMatcherImpl::ContainsMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2407 · function

```
testing::internal::ContainsMatcherImpl::ContainsMatcherImpl(InnerMatcher inner_matcher)
```

AST · строки 2407–2408

```
2408 Инициализирует — : QuantifierMatcherImpl<Container>(inner_matcher)
2408 Пустое тело функции.
```

<a id="sym-1820831"></a>

## testing::internal::ContainsMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2411 · function

```
void testing::internal::ContainsMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 2411–2414

```
2412 Операция — *os << "contains at least one element that "
2413 Вызывает this->inner_matcher_.DescribeTo(os)
```

<a id="sym-1820832"></a>

## testing::internal::ContainsMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2416 · function

```
void testing::internal::ContainsMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2416–2419

```
2417 Операция — *os << "doesn't contain any element that "
2418 Вызывает this->inner_matcher_.DescribeTo(os)
```

<a id="sym-1820833"></a>

## testing::internal::ContainsMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2421 · function

```
bool testing::internal::ContainsMatcherImpl::MatchAndExplain(Container container,MatchResultListener * listener) const
```

Возвращает результат this->MatchAndExplainImpl с аргументами false, container, listener. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2421–2424

```
2423 Возвращает this->MatchAndExplainImpl(false, container, listener)
```

<a id="sym-1820834"></a>

## testing::internal::ContainsMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2427 · prototype

```
testing::internal::ContainsMatcherImpl::GTEST_DISALLOW_ASSIGN_(ContainsMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820835"></a>

## testing::internal::EachMatcherImpl::EachMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2436 · function

```
testing::internal::EachMatcherImpl::EachMatcherImpl(InnerMatcher inner_matcher)
```

AST · строки 2436–2437

```
2437 Инициализирует — : QuantifierMatcherImpl<Container>(inner_matcher)
2437 Пустое тело функции.
```

<a id="sym-1820836"></a>

## testing::internal::EachMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2440 · function

```
void testing::internal::EachMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 2440–2443

```
2441 Операция — *os << "only contains elements that "
2442 Вызывает this->inner_matcher_.DescribeTo(os)
```

<a id="sym-1820837"></a>

## testing::internal::EachMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2445 · function

```
void testing::internal::EachMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2445–2448

```
2446 Операция — *os << "contains some element that "
2447 Вызывает this->inner_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820838"></a>

## testing::internal::EachMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2450 · function

```
bool testing::internal::EachMatcherImpl::MatchAndExplain(Container container,MatchResultListener * listener) const
```

Возвращает результат this->MatchAndExplainImpl с аргументами true, container, listener. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2450–2453

```
2452 Возвращает this->MatchAndExplainImpl(true, container, listener)
```

<a id="sym-1820839"></a>

## testing::internal::EachMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2456 · prototype

```
testing::internal::EachMatcherImpl::GTEST_DISALLOW_ASSIGN_(EachMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820840"></a>

## testing::internal::ContainsMatcher::ContainsMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2463 · function

```
testing::internal::ContainsMatcher::ContainsMatcher(M m)
```

AST · строки 2463–2463

```
2463 Инициализирует — : inner_matcher_(m)
2463 Пустое тело функции.
```

<a id="sym-1820841"></a>

## testing::internal::ContainsMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2466 · function

```
testing::internal::ContainsMatcher::operator Matcher<Container>() const
```

Границы Ctags · строки 2466–2469

```
2467 Возвращает Matcher<Container>( new ContainsMatcherImpl<const Container&>(inner_matcher_))
```

<a id="sym-1820842"></a>

## testing::internal::ContainsMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2474 · prototype

```
testing::internal::ContainsMatcher::GTEST_DISALLOW_ASSIGN_(ContainsMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820843"></a>

## testing::internal::EachMatcher::EachMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2481 · function

```
testing::internal::EachMatcher::EachMatcher(M m)
```

AST · строки 2481–2481

```
2481 Инициализирует — : inner_matcher_(m)
2481 Пустое тело функции.
```

<a id="sym-1820844"></a>

## testing::internal::EachMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2484 · function

```
testing::internal::EachMatcher::operator Matcher<Container>() const
```

Границы Ctags · строки 2484–2487

```
2485 Возвращает Matcher<Container>( new EachMatcherImpl<const Container&>(inner_matcher_))
```

<a id="sym-1820845"></a>

## testing::internal::EachMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2492 · prototype

```
testing::internal::EachMatcher::GTEST_DISALLOW_ASSIGN_(EachMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820846"></a>

## testing::internal::pair_getters::First

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2501 · function

```
decltype(get<0> (x)) testing::internal::pair_getters::First(T & x,Rank1)
```

AST · строки 2501–2503

```
2502 Возвращает get<0>(x)
```

<a id="sym-1820847"></a>

## testing::internal::pair_getters::First

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2505 · function

```
decltype((x.first)) testing::internal::pair_getters::First(T & x,Rank0)
```

AST · строки 2505–2507

```
2506 Возвращает x.first
```

<a id="sym-1820848"></a>

## testing::internal::pair_getters::Second

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2510 · function

```
decltype(get<1> (x)) testing::internal::pair_getters::Second(T & x,Rank1)
```

AST · строки 2510–2512

```
2511 Возвращает get<1>(x)
```

<a id="sym-1820849"></a>

## testing::internal::pair_getters::Second

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2514 · function

```
decltype((x.second)) testing::internal::pair_getters::Second(T & x,Rank0)
```

AST · строки 2514–2516

```
2515 Возвращает x.second
```

<a id="sym-1820850"></a>

## testing::internal::KeyMatcherImpl::KeyMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2530 · function

```
testing::internal::KeyMatcherImpl::KeyMatcherImpl(InnerMatcher inner_matcher)
```

AST · строки 2530–2533

```
2531 Инициализирует — : inner_matcher_( testing::SafeMatcherCast<const KeyType&>(inner_matcher))
2532 Пустое тело функции.
```

<a id="sym-1820851"></a>

## testing::internal::KeyMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2537 · function

```
bool testing::internal::KeyMatcherImpl::MatchAndExplain(PairType key_value,MatchResultListener * listener) const
```

AST · строки 2537–2547

```
2539 Объявляет — StringMatchResultListener inner_listener;
2540 Объявляет — const bool match = inner_matcher_.MatchAndExplain( pair_getters::First(key_value, Rank0()), &inner_listener);
2542 Объявляет — const std::string explanation = inner_listener.str();
2543 Если (explanation != "")
2544   Операция — *listener << "whose first field is a value " << explanation
2546 Возвращает match
```

<a id="sym-1820852"></a>

## testing::internal::KeyMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2550 · function

```
void testing::internal::KeyMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 2550–2553

```
2551 Операция — *os << "has a key that "
2552 Вызывает inner_matcher_.DescribeTo(os)
```

<a id="sym-1820853"></a>

## testing::internal::KeyMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2556 · function

```
void testing::internal::KeyMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2556–2559

```
2557 Операция — *os << "doesn't have a key that "
2558 Вызывает inner_matcher_.DescribeTo(os)
```

<a id="sym-1820854"></a>

## testing::internal::KeyMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2564 · prototype

```
testing::internal::KeyMatcherImpl::GTEST_DISALLOW_ASSIGN_(KeyMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820855"></a>

## testing::internal::KeyMatcher::KeyMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2571 · function

```
testing::internal::KeyMatcher::KeyMatcher(M m)
```

AST · строки 2571–2571

```
2571 Инициализирует — : matcher_for_key_(m)
2571 Пустое тело функции.
```

<a id="sym-1820856"></a>

## testing::internal::KeyMatcher::operator Matcher<PairType>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2574 · function

```
testing::internal::KeyMatcher::operator Matcher<PairType>() const
```

Границы Ctags · строки 2574–2577

```
2575 Возвращает Matcher<PairType>( new KeyMatcherImpl<const PairType&>(matcher_for_key_))
```

<a id="sym-1820857"></a>

## testing::internal::KeyMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2582 · prototype

```
testing::internal::KeyMatcher::GTEST_DISALLOW_ASSIGN_(KeyMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820858"></a>

## testing::internal::PairMatcherImpl::PairMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2595 · function

```
testing::internal::PairMatcherImpl::PairMatcherImpl(FirstMatcher first_matcher,SecondMatcher second_matcher)
```

AST · строки 2595–2600

```
2596 Инициализирует — : first_matcher_( testing::SafeMatcherCast<const FirstType&>(first_matcher)), second_matcher_( testing::SafeMatcherCast<const SecondType&>(second_matcher))
2599 Пустое тело функции.
```

<a id="sym-1820859"></a>

## testing::internal::PairMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2603 · function

```
void testing::internal::PairMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 2603–2608

```
2604 Операция — *os << "has a first field that "
2605 Вызывает first_matcher_.DescribeTo(os)
2606 Операция — *os << ", and has a second field that "
2607 Вызывает second_matcher_.DescribeTo(os)
```

<a id="sym-1820860"></a>

## testing::internal::PairMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2611 · function

```
void testing::internal::PairMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2611–2616

```
2612 Операция — *os << "has a first field that "
2613 Вызывает first_matcher_.DescribeNegationTo(os)
2614 Операция — *os << ", or has a second field that "
2615 Вызывает second_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820861"></a>

## testing::internal::PairMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2620 · function

```
bool testing::internal::PairMatcherImpl::MatchAndExplain(PairType a_pair,MatchResultListener * listener) const
```

AST · строки 2620–2645

```
2622 Если (!listener->IsInterested())
2625   Возвращает first_matcher_.Matches(pair_getters::First(a_pair, Rank0())) && second_matcher_.Matches(pair_getters::Second(a_pair, Rank0()))
2628 Объявляет — StringMatchResultListener first_inner_listener;
2629 Если (!first_matcher_.MatchAndExplain(pair_getters::First(a_pair, Rank0()), &first_inner_listener))
2631   Операция — *listener << "whose first field does not match"
2632   Вызывает PrintIfNotEmpty(first_inner_listener.str(), listener->stream())
2633   Возвращает false
2635 Объявляет — StringMatchResultListener second_inner_listener;
2636 Если (!second_matcher_.MatchAndExplain(pair_getters::Second(a_pair, Rank0()), &second_inner_listener))
2638   Операция — *listener << "whose second field does not match"
2639   Вызывает PrintIfNotEmpty(second_inner_listener.str(), listener->stream())
2640   Возвращает false
2642 Вызывает ExplainSuccess(first_inner_listener.str(), second_inner_listener.str(), listener)
2644 Возвращает true
```

<a id="sym-1820862"></a>

## testing::internal::PairMatcherImpl::ExplainSuccess

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2648 · function

```
void testing::internal::PairMatcherImpl::ExplainSuccess(const std::string & first_explanation,const std::string & second_explanation,MatchResultListener * listener) const
```

AST · строки 2648–2664

```
2651 Операция — *listener << "whose both fields match"
2652 Если (first_explanation != "")
2653   Операция — *listener << ", where the first field is a value " << first_explanation
2655 Если (second_explanation != "")
2656   Операция — *listener << ", "
2657   Если (first_explanation != "")
2658     Операция — *listener << "and "
2659   Иначе
2660     Операция — *listener << "where "
2662   Операция — *listener << "the second field is a value " << second_explanation
```

<a id="sym-1820863"></a>

## testing::internal::PairMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2669 · prototype

```
testing::internal::PairMatcherImpl::GTEST_DISALLOW_ASSIGN_(PairMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820864"></a>

## testing::internal::PairMatcher::PairMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2676 · function

```
testing::internal::PairMatcher::PairMatcher(FirstMatcher first_matcher,SecondMatcher second_matcher)
```

AST · строки 2676–2677

```
2677 Инициализирует — : first_matcher_(first_matcher), second_matcher_(second_matcher)
2677 Пустое тело функции.
```

<a id="sym-1820865"></a>

## testing::internal::PairMatcher::operator Matcher<PairType>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2680 · function

```
testing::internal::PairMatcher::operator Matcher<PairType>() const
```

Границы Ctags · строки 2680–2683

```
2681 Возвращает Matcher<PairType>( new PairMatcherImpl<const PairType&>(first_matcher_, second_matcher_))
```

<a id="sym-1820866"></a>

## testing::internal::PairMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2689 · prototype

```
testing::internal::PairMatcher::GTEST_DISALLOW_ASSIGN_(PairMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820867"></a>

## testing::internal::ElementsAreMatcherImpl::ElementsAreMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2705 · function

```
testing::internal::ElementsAreMatcherImpl::ElementsAreMatcherImpl(InputIter first,InputIter last)
```

AST · строки 2705–2709

```
2706 Цикл с условием — while (first != last)
2707   Вызывает matchers_.push_back(MatcherCast<const Element&>(*first++))
```

<a id="sym-1820868"></a>

## testing::internal::ElementsAreMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2712 · function

```
void testing::internal::ElementsAreMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 2712–2728

```
2713 Если (count() == 0)
2714   Операция — *os << "is empty"
2715 Иначе
2715   Если (count() == 1)
2716     Операция — *os << "has 1 element that "
2717     Вызывает matchers_[0].DescribeTo(os)
2718   Иначе
2719     Операция — *os << "has " << Elements(count()) << " where\n"
2720     Цикл — for (size_t i = 0; i != count(); ++i)
2721       Операция — *os << "element #" << i << " "
2722       Вызывает matchers_[i].DescribeTo(os)
2723       Если (i + 1 < count())
2724         Операция — *os << ",\n"
```

<a id="sym-1820869"></a>

## testing::internal::ElementsAreMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2731 · function

```
void testing::internal::ElementsAreMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 2731–2745

```
2732 Если (count() == 0)
2733   Операция — *os << "isn't empty"
2734   Завершает вызов без значения
2737 Операция — *os << "doesn't have " << Elements(count()) << ", or\n"
2738 Цикл — for (size_t i = 0; i != count(); ++i)
2739   Операция — *os << "element #" << i << " "
2740   Вызывает matchers_[i].DescribeNegationTo(os)
2741   Если (i + 1 < count())
2742     Операция — *os << ", or\n"
```

<a id="sym-1820870"></a>

## testing::internal::ElementsAreMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2747 · function

```
bool testing::internal::ElementsAreMatcherImpl::MatchAndExplain(Container container,MatchResultListener * listener) const
```

AST · строки 2747–2825

```
2752 Объявляет — const bool listener_interested = listener->IsInterested();
2755 Объявляет — ::std::vector<std::string> explanations(count());
2756 Объявляет — StlContainerReference stl_container = View::ConstReference(container);
2757 Объявляет — typename StlContainer::const_iterator it = stl_container.begin();
2758 Объявляет — size_t exam_pos = 0;
2759 Объявляет — bool mismatch_found = false;
2764 Цикл — for (; it != stl_container.end() && exam_pos != count(); ++it, ++exam_pos)
2765   Объявляет — bool match;
2766   Если (listener_interested)
2767     Объявляет — StringMatchResultListener s;
2768     Записывает в match значение matchers_[exam_pos].MatchAndExplain(*it, &s)
2769     Записывает в explanations[exam_pos] значение s.str()
2770   Иначе
2771     Записывает в match значение matchers_[exam_pos].Matches(*it)
2774   Если (!match)
2775     Записывает в mismatch_found значение true
2776     Выходит из ближайшего цикла или switch — break;
2784 Объявляет — size_t actual_count = exam_pos;
2785 Цикл — for (; it != stl_container.end(); ++it)
2786   Операция — ++actual_count
2789 Если (actual_count != count())
2794   Если (listener_interested && (actual_count != 0))
2795     Операция — *listener << "which has " << Elements(actual_count)
2797   Возвращает false
2800 Если (mismatch_found)
2802   Если (listener_interested)
2803     Операция — *listener << "whose element #" << exam_pos << " doesn't match"
2804     Вызывает PrintIfNotEmpty(explanations[exam_pos], listener->stream())
2806   Возвращает false
2811 Если (listener_interested)
2812   Объявляет — bool reason_printed = false;
2813   Цикл — for (size_t i = 0; i != count(); ++i)
2814     Объявляет — const std::string& s = explanations[i];
2815     Если (!s.empty())
2816       Если (reason_printed)
2817         Операция — *listener << ",\nand "
2819       Операция — *listener << "whose element #" << i << " matches, " << s
2820       Записывает в reason_printed значение true
2824 Возвращает true
```

<a id="sym-1820871"></a>

## testing::internal::ElementsAreMatcherImpl::Elements

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2828 · function

```
Message testing::internal::ElementsAreMatcherImpl::Elements(size_t count)
```

AST · строки 2828–2830

```
2829 Возвращает Message() << count << (count == 1 ? " element" : " elements")
```

<a id="sym-1820872"></a>

## testing::internal::ElementsAreMatcherImpl::count

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2832 · function

```
size_t testing::internal::ElementsAreMatcherImpl::count() const
```

Возвращает результат matchers_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2832–2832

```
2832 Возвращает matchers_.size()
```

<a id="sym-1820873"></a>

## testing::internal::ElementsAreMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2836 · prototype

```
testing::internal::ElementsAreMatcherImpl::GTEST_DISALLOW_ASSIGN_(ElementsAreMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820874"></a>

## testing::internal::MatchMatrix::MatchMatrix

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2845 · function

```
testing::internal::MatchMatrix::MatchMatrix(size_t num_elements,size_t num_matchers)
```

AST · строки 2845–2849

```
2846 Инициализирует — : num_elements_(num_elements), num_matchers_(num_matchers), matched_(num_elements_* num_matchers_, 0)
2848 Пустое тело функции.
```

<a id="sym-1820875"></a>

## testing::internal::MatchMatrix::LhsSize

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2851 · function

```
size_t testing::internal::MatchMatrix::LhsSize() const
```

AST · строки 2851–2851

```
2851 Возвращает num_elements_
```

<a id="sym-1820876"></a>

## testing::internal::MatchMatrix::RhsSize

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2852 · function

```
size_t testing::internal::MatchMatrix::RhsSize() const
```

AST · строки 2852–2852

```
2852 Возвращает num_matchers_
```

<a id="sym-1820877"></a>

## testing::internal::MatchMatrix::HasEdge

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2853 · function

```
bool testing::internal::MatchMatrix::HasEdge(size_t ilhs,size_t irhs) const
```

AST · строки 2853–2855

```
2854 Возвращает matched_[SpaceIndex(ilhs, irhs)] == 1
```

<a id="sym-1820878"></a>

## testing::internal::MatchMatrix::SetEdge

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2856 · function

```
void testing::internal::MatchMatrix::SetEdge(size_t ilhs,size_t irhs,bool b)
```

AST · строки 2856–2858

```
2857 Записывает в matched_[SpaceIndex(ilhs, irhs)] значение b ? 1 : 0
```

<a id="sym-1820879"></a>

## testing::internal::MatchMatrix::NextGraph

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2863 · prototype

```
bool testing::internal::MatchMatrix::NextGraph()
```

Комментарий исходника

```
Treating the connectivity matrix as a (LhsSize()*RhsSize())-bit number,
adds 1 to that number; returns false if incrementing the graph left it
empty.
```

<a id="sym-1820880"></a>

## testing::internal::MatchMatrix::Randomize

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2865 · prototype

```
void testing::internal::MatchMatrix::Randomize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1820881"></a>

## testing::internal::MatchMatrix::DebugString

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2867 · prototype

```
std::string testing::internal::MatchMatrix::DebugString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1820882"></a>

## testing::internal::MatchMatrix::SpaceIndex

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2870 · function

```
size_t testing::internal::MatchMatrix::SpaceIndex(size_t ilhs,size_t irhs) const
```

AST · строки 2870–2872

```
2871 Возвращает ilhs * num_matchers_ + irhs
```

<a id="sym-1820883"></a>

## testing::internal::FindMaxBipartiteMatching

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2889 · prototype

```
GTEST_API_ ElementMatcherPairs testing::internal::FindMaxBipartiteMatching(const MatchMatrix & g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1820884"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::UnorderedElementsAreMatcherImplBase

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2904 · function

```
testing::internal::UnorderedElementsAreMatcherImplBase::UnorderedElementsAreMatcherImplBase(UnorderedMatcherRequire::Flags matcher_flags)
```

AST · строки 2904–2906

```
2906 Инициализирует — : match_flags_(matcher_flags)
2906 Пустое тело функции.
```

<a id="sym-1820885"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::DescribeToImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2914 · prototype

```
void testing::internal::UnorderedElementsAreMatcherImplBase::DescribeToImpl(::std::ostream * os) const
```

Комментарий исходника

```
Describes this UnorderedElementsAre matcher.
```

<a id="sym-1820886"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::DescribeNegationToImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2917 · prototype

```
void testing::internal::UnorderedElementsAreMatcherImplBase::DescribeNegationToImpl(::std::ostream * os) const
```

Комментарий исходника

```
Describes the negation of this UnorderedElementsAre matcher.
```

<a id="sym-1820887"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::VerifyMatchMatrix

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2919 · prototype

```
bool testing::internal::UnorderedElementsAreMatcherImplBase::VerifyMatchMatrix(const::std::vector<std::string> & element_printouts,const MatchMatrix & matrix,MatchResultListener * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1820888"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::FindPairing

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2923 · prototype

```
bool testing::internal::UnorderedElementsAreMatcherImplBase::FindPairing(const MatchMatrix & matrix,MatchResultListener * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1820889"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::matcher_describers

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2926 · function

```
MatcherDescriberVec & testing::internal::UnorderedElementsAreMatcherImplBase::matcher_describers()
```

Границы Ctags · строки 2926–2928

```
2927 Возвращает matcher_describers_
```

<a id="sym-1820890"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::Elements

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2930 · function

```
Message testing::internal::UnorderedElementsAreMatcherImplBase::Elements(size_t n)
```

AST · строки 2930–2932

```
2931 Возвращает Message() << n << " element" << (n == 1 ? "" : "s")
```

<a id="sym-1820891"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::match_flags

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2934 · function

```
UnorderedMatcherRequire::Flags testing::internal::UnorderedElementsAreMatcherImplBase::match_flags() const
```

AST · строки 2934–2934

```
2934 Возвращает match_flags_
```

<a id="sym-1820892"></a>

## testing::internal::UnorderedElementsAreMatcherImplBase::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2940 · prototype

```
testing::internal::UnorderedElementsAreMatcherImplBase::GTEST_DISALLOW_ASSIGN_(UnorderedElementsAreMatcherImplBase)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820893"></a>

## testing::internal::UnorderedElementsAreMatcherImpl::UnorderedElementsAreMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2958 · function

```
testing::internal::UnorderedElementsAreMatcherImpl::UnorderedElementsAreMatcherImpl(UnorderedMatcherRequire::Flags matcher_flags,InputIter first,InputIter last)
```

AST · строки 2958–2965

```
2960 Инициализирует — : UnorderedElementsAreMatcherImplBase(matcher_flags)
2961 Цикл — for (; first != last; ++first)
2962   Вызывает matchers_.push_back(MatcherCast<const Element&>(*first))
2963   Вызывает matcher_describers().push_back(matchers_.back().GetDescriber())
```

<a id="sym-1820894"></a>

## testing::internal::UnorderedElementsAreMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2968 · function

```
void testing::internal::UnorderedElementsAreMatcherImpl::DescribeTo(::std::ostream * os) const
```

Возвращает результат UnorderedElementsAreMatcherImplBase::DescribeToImpl с аргументами os. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2968–2970

```
2969 Возвращает UnorderedElementsAreMatcherImplBase::DescribeToImpl(os)
```

<a id="sym-1820895"></a>

## testing::internal::UnorderedElementsAreMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2973 · function

```
void testing::internal::UnorderedElementsAreMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

Возвращает результат UnorderedElementsAreMatcherImplBase::DescribeNegationToImpl с аргументами os. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2973–2975

```
2974 Возвращает UnorderedElementsAreMatcherImplBase::DescribeNegationToImpl(os)
```

<a id="sym-1820896"></a>

## testing::internal::UnorderedElementsAreMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 2977 · function

```
bool testing::internal::UnorderedElementsAreMatcherImpl::MatchAndExplain(Container container,MatchResultListener * listener) const
```

AST · строки 2977–3004

```
2979 Объявляет — StlContainerReference stl_container = View::ConstReference(container);
2980 Объявляет — ::std::vector<std::string> element_printouts;
2981 Объявляет — MatchMatrix matrix = AnalyzeElements(stl_container.begin(), stl_container.end(), &element_printouts, listener);
2985 Если (matrix.LhsSize() == 0 && matrix.RhsSize() == 0)
2986   Возвращает true
2989 Если (match_flags() == UnorderedMatcherRequire::ExactMatch)
2990   Если (matrix.LhsSize() != matrix.RhsSize())
2995     Если (matrix.LhsSize() != 0 && listener->IsInterested())
2996       Операция — *listener << "which has " << Elements(matrix.LhsSize())
2998     Возвращает false
3002 Возвращает VerifyMatchMatrix(element_printouts, matrix, listener) && FindPairing(matrix, listener)
```

<a id="sym-1820897"></a>

## testing::internal::UnorderedElementsAreMatcherImpl::AnalyzeElements

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3008 · function

```
MatchMatrix testing::internal::UnorderedElementsAreMatcherImpl::AnalyzeElements(ElementIter elem_first,ElementIter elem_last,::std::vector<std::string> * element_printouts,MatchResultListener * listener) const
```

AST · строки 3008–3031

```
3011 Вызывает element_printouts->clear()
3012 Объявляет — ::std::vector<char> did_match;
3013 Объявляет — size_t num_elements = 0;
3014 Цикл — for (; elem_first != elem_last; ++num_elements, ++elem_first)
3015   Если (listener->IsInterested())
3016     Вызывает element_printouts->push_back(PrintToString(*elem_first))
3018   Цикл — for (size_t irhs = 0; irhs != matchers_.size(); ++irhs)
3019     Вызывает did_match.push_back(Matches(matchers_[irhs])(*elem_first))
3023 Объявляет — MatchMatrix matrix(num_elements, matchers_.size());
3024 Объявляет — ::std::vector<char>::const_iterator did_match_iter = did_match.begin();
3025 Цикл — for (size_t ilhs = 0; ilhs != num_elements; ++ilhs)
3026   Цикл — for (size_t irhs = 0; irhs != matchers_.size(); ++irhs)
3027     Вызывает matrix.SetEdge(ilhs, irhs, *did_match_iter++ != 0)
3030 Возвращает matrix
```

<a id="sym-1820898"></a>

## testing::internal::UnorderedElementsAreMatcherImpl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3035 · prototype

```
testing::internal::UnorderedElementsAreMatcherImpl::GTEST_DISALLOW_ASSIGN_(UnorderedElementsAreMatcherImpl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820899"></a>

## testing::internal::CastAndAppendTransform::operator ()

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3043 · function

```
Matcher<Target> testing::internal::CastAndAppendTransform::operator ()(const Arg & a) const
```

AST · строки 3043–3045

```
3044 Возвращает MatcherCast<Target>(a)
```

<a id="sym-1820900"></a>

## testing::internal::UnorderedElementsAreMatcher::UnorderedElementsAreMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3052 · function

```
testing::internal::UnorderedElementsAreMatcher::UnorderedElementsAreMatcher(const MatcherTuple & args)
```

AST · строки 3052–3053

```
3053 Инициализирует — : matchers_(args)
3053 Пустое тело функции.
```

<a id="sym-1820901"></a>

## testing::internal::UnorderedElementsAreMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3056 · function

```
testing::internal::UnorderedElementsAreMatcher::operator Matcher<Container>() const
```

Границы Ctags с фрагментами · строки 3056–3069

```
3057 Операция — typedef GTEST_REMOVE_REFERENCE_AND_CONST_(Container)
3057 Операция — RawContainer
3058 Операция — typedef typename internal::StlContainerView<RawContainer>::type View;
3059 Операция — typedef typename View::value_type Element;
3060 Операция — typedef ::std::vector<Matcher<const Element&> > MatcherVec;
3061 Объявляет — MatcherVec matchers;
3062 Вызывает matchers.reserve(::std::tuple_size<MatcherTuple>::value)
3063 Вызывает TransformTupleValues(CastAndAppendTransform<const Element&>(), matchers_, ::std::back_inserter(matchers))
3065 Возвращает Matcher<Container>( new UnorderedElementsAreMatcherImpl<const Container&>( UnorderedMatcherRequire::ExactMatch, matchers.begin(), matchers.end()))
```

<a id="sym-1820902"></a>

## testing::internal::UnorderedElementsAreMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3073 · prototype

```
testing::internal::UnorderedElementsAreMatcher::GTEST_DISALLOW_ASSIGN_(UnorderedElementsAreMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820903"></a>

## testing::internal::ElementsAreMatcher::ElementsAreMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3080 · function

```
testing::internal::ElementsAreMatcher::ElementsAreMatcher(const MatcherTuple & args)
```

AST · строки 3080–3080

```
3080 Инициализирует — : matchers_(args)
3080 Пустое тело функции.
```

<a id="sym-1820904"></a>

## testing::internal::ElementsAreMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3083 · function

```
testing::internal::ElementsAreMatcher::operator Matcher<Container>() const
```

Границы Ctags с фрагментами · строки 3083–3099

```
3084 Вызывает GTEST_COMPILE_ASSERT_( !IsHashTable<GTEST_REMOVE_REFERENCE_AND_CONST_(Container)>::value || ::std::tuple_size<MatcherTuple>::value < 2, use_UnorderedElementsAre_with_hash_tables)
3089 Операция — typedef GTEST_REMOVE_REFERENCE_AND_CONST_(Container)
3089 Операция — RawContainer
3090 Операция — typedef typename internal::StlContainerView<RawContainer>::type View;
3091 Операция — typedef typename View::value_type Element;
3092 Операция — typedef ::std::vector<Matcher<const Element&> > MatcherVec;
3093 Объявляет — MatcherVec matchers;
3094 Вызывает matchers.reserve(::std::tuple_size<MatcherTuple>::value)
3095 Вызывает TransformTupleValues(CastAndAppendTransform<const Element&>(), matchers_, ::std::back_inserter(matchers))
3097 Возвращает Matcher<Container>(new ElementsAreMatcherImpl<const Container&>( matchers.begin(), matchers.end()))
```

<a id="sym-1820905"></a>

## testing::internal::ElementsAreMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3103 · prototype

```
testing::internal::ElementsAreMatcher::GTEST_DISALLOW_ASSIGN_(ElementsAreMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820906"></a>

## testing::internal::UnorderedElementsAreArrayMatcher::UnorderedElementsAreArrayMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3111 · function

```
testing::internal::UnorderedElementsAreArrayMatcher::UnorderedElementsAreArrayMatcher(UnorderedMatcherRequire::Flags match_flags,Iter first,Iter last)
```

AST · строки 3111–3113

```
3113 Инициализирует — : match_flags_(match_flags), matchers_(first, last)
3113 Пустое тело функции.
```

<a id="sym-1820907"></a>

## testing::internal::UnorderedElementsAreArrayMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3116 · function

```
testing::internal::UnorderedElementsAreArrayMatcher::operator Matcher<Container>() const
```

Границы Ctags · строки 3116–3120

```
3117 Возвращает Matcher<Container>( new UnorderedElementsAreMatcherImpl<const Container&>( match_flags_, matchers_.begin(), matchers_.end()))
```

<a id="sym-1820908"></a>

## testing::internal::UnorderedElementsAreArrayMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3126 · prototype

```
testing::internal::UnorderedElementsAreArrayMatcher::GTEST_DISALLOW_ASSIGN_(UnorderedElementsAreArrayMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820909"></a>

## testing::internal::ElementsAreArrayMatcher::ElementsAreArrayMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3134 · function

```
testing::internal::ElementsAreArrayMatcher::ElementsAreArrayMatcher(Iter first,Iter last)
```

AST · строки 3134–3134

```
3134 Инициализирует — : matchers_(first, last)
3134 Пустое тело функции.
```

<a id="sym-1820910"></a>

## testing::internal::ElementsAreArrayMatcher::operator Matcher<Container>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3137 · function

```
testing::internal::ElementsAreArrayMatcher::operator Matcher<Container>() const
```

Границы Ctags · строки 3137–3144

```
3138 Вызывает GTEST_COMPILE_ASSERT_( !IsHashTable<GTEST_REMOVE_REFERENCE_AND_CONST_(Container)>::value, use_UnorderedElementsAreArray_with_hash_tables)
3142 Возвращает Matcher<Container>(new ElementsAreMatcherImpl<const Container&>( matchers_.begin(), matchers_.end()))
```

<a id="sym-1820911"></a>

## testing::internal::ElementsAreArrayMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3149 · prototype

```
testing::internal::ElementsAreArrayMatcher::GTEST_DISALLOW_ASSIGN_(ElementsAreArrayMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820912"></a>

## testing::internal::BoundSecondMatcher::BoundSecondMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3164 · function

```
testing::internal::BoundSecondMatcher::BoundSecondMatcher(const Tuple2Matcher & tm,const Second & second)
```

AST · строки 3164–3165

```
3165 Инициализирует — : tuple2_matcher_(tm), second_value_(second)
3165 Пустое тело функции.
```

<a id="sym-1820913"></a>

## testing::internal::BoundSecondMatcher::operator Matcher<T>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3168 · function

```
testing::internal::BoundSecondMatcher::operator Matcher<T>() const
```

Границы Ctags · строки 3168–3170

```
3169 Возвращает MakeMatcher(new Impl<T>(tuple2_matcher_, second_value_))
```

<a id="sym-1820914"></a>

## testing::internal::BoundSecondMatcher::operator =

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3180 · function

```
void testing::internal::BoundSecondMatcher::operator =(const BoundSecondMatcher &)
```

AST · строки 3180–3182

```
3181 Операция — GTEST_LOG_(FATAL) << "BoundSecondMatcher should never be assigned."
```

<a id="sym-1820915"></a>

## testing::internal::BoundSecondMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3190 · function

```
testing::internal::BoundSecondMatcher::Impl::Impl(const Tuple2Matcher & tm,const Second & second)
```

AST · строки 3190–3192

```
3191 Инициализирует — : mono_tuple2_matcher_(SafeMatcherCast<const ArgTuple&>(tm)), second_value_(second)
3192 Пустое тело функции.
```

<a id="sym-1820916"></a>

## testing::internal::BoundSecondMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3194 · function

```
void testing::internal::BoundSecondMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 3194–3199

```
3195 Операция — *os << "and "
3196 Вызывает UniversalPrint(second_value_, os)
3197 Операция — *os << " "
3198 Вызывает mono_tuple2_matcher_.DescribeTo(os)
```

<a id="sym-1820917"></a>

## testing::internal::BoundSecondMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3201 · function

```
bool testing::internal::BoundSecondMatcher::Impl::MatchAndExplain(T x,MatchResultListener * listener) const
```

AST · строки 3201–3204

```
3202 Возвращает mono_tuple2_matcher_.MatchAndExplain(ArgTuple(x, second_value_), listener)
```

<a id="sym-1820918"></a>

## testing::internal::BoundSecondMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3210 · prototype

```
testing::internal::BoundSecondMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820919"></a>

## testing::internal::MatcherBindSecond

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3222 · function

```
BoundSecondMatcher<Tuple2Matcher,Second> testing::internal::MatcherBindSecond(const Tuple2Matcher & tm,const Second & second)
```

AST · строки 3222–3225

```
3224 Возвращает BoundSecondMatcher<Tuple2Matcher, Second>(tm, second)
```

<a id="sym-1820920"></a>

## testing::internal::FormatMatcherDescription

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3232 · prototype

```
GTEST_API_ std::string testing::internal::FormatMatcherDescription(bool negation,const char * matcher_name,const Strings & param_values)
```

Комментарий исходника

```
Returns the description for a matcher defined using the MATCHER*()
macro where the user-supplied description string is "", if
'negation' is false; otherwise returns the description of the
negation of the matcher.  'param_values' contains a list of strings
that are the print-out of the matcher's parameters.
```

<a id="sym-1820921"></a>

## testing::internal::OptionalMatcher::OptionalMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3240 · function

```
testing::internal::OptionalMatcher::OptionalMatcher(const ValueMatcher & value_matcher)
```

AST · строки 3240–3241

```
3241 Инициализирует — : value_matcher_(value_matcher)
3241 Пустое тело функции.
```

<a id="sym-1820922"></a>

## testing::internal::OptionalMatcher::operator Matcher<Optional>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3244 · function

```
testing::internal::OptionalMatcher::operator Matcher<Optional>() const
```

Границы Ctags · строки 3244–3246

```
3245 Возвращает Matcher<Optional>(new Impl<const Optional&>(value_matcher_))
```

<a id="sym-1820923"></a>

## testing::internal::OptionalMatcher::Impl::Impl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3253 · function

```
testing::internal::OptionalMatcher::Impl::Impl(const ValueMatcher & value_matcher)
```

AST · строки 3253–3254

```
3254 Инициализирует — : value_matcher_(MatcherCast<ValueType>(value_matcher))
3254 Пустое тело функции.
```

<a id="sym-1820924"></a>

## testing::internal::OptionalMatcher::Impl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3256 · function

```
void testing::internal::OptionalMatcher::Impl::DescribeTo(::std::ostream * os) const
```

AST · строки 3256–3259

```
3257 Операция — *os << "value "
3258 Вызывает value_matcher_.DescribeTo(os)
```

<a id="sym-1820925"></a>

## testing::internal::OptionalMatcher::Impl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3261 · function

```
void testing::internal::OptionalMatcher::Impl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 3261–3264

```
3262 Операция — *os << "value "
3263 Вызывает value_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820926"></a>

## testing::internal::OptionalMatcher::Impl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3266 · function

```
bool testing::internal::OptionalMatcher::Impl::MatchAndExplain(Optional optional,MatchResultListener * listener) const
```

AST · строки 3266–3279

```
3268 Если (!optional)
3269   Операция — *listener << "which is not engaged"
3270   Возвращает false
3272 Объявляет — const ValueType& value = *optional;
3273 Объявляет — StringMatchResultListener value_listener;
3274 Объявляет — const bool match = value_matcher_.MatchAndExplain(value, &value_listener);
3275 Операция — *listener << "whose value " << PrintToString(value) << (match ? " matches" : " doesn't match")
3277 Вызывает PrintIfNotEmpty(value_listener.str(), listener->stream())
3278 Возвращает match
```

<a id="sym-1820927"></a>

## testing::internal::OptionalMatcher::Impl::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3283 · prototype

```
testing::internal::OptionalMatcher::Impl::GTEST_DISALLOW_ASSIGN_(Impl)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820928"></a>

## testing::internal::OptionalMatcher::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3288 · prototype

```
testing::internal::OptionalMatcher::GTEST_DISALLOW_ASSIGN_(OptionalMatcher)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1820929"></a>

## testing::internal::variant_matcher::holds_alternative

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3294 · function

```
void testing::internal::variant_matcher::holds_alternative()
```

AST · строки 3294–3294

```
3294 Пустое тело функции.
```

<a id="sym-1820930"></a>

## testing::internal::variant_matcher::get

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3296 · function

```
void testing::internal::variant_matcher::get()
```

AST · строки 3296–3296

```
3296 Пустое тело функции.
```

<a id="sym-1820931"></a>

## testing::internal::variant_matcher::VariantMatcher::VariantMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3302 · function

```
testing::internal::variant_matcher::VariantMatcher::VariantMatcher(::testing::Matcher<const T &> matcher)
```

AST · строки 3302–3303

```
3303 Инициализирует — : matcher_(std::move(matcher))
3303 Пустое тело функции.
```

<a id="sym-1820932"></a>

## testing::internal::variant_matcher::VariantMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3306 · function

```
bool testing::internal::variant_matcher::VariantMatcher::MatchAndExplain(const Variant & value,::testing::MatchResultListener * listener) const
```

AST · строки 3306–3325

```
3308 Объявляет — using std::get;
3309 Если (!listener->IsInterested())
3310   Возвращает holds_alternative<T>(value) && matcher_.Matches(get<T>(value))
3313 Если (!holds_alternative<T>(value))
3314   Операция — *listener << "whose value is not of type '" << GetTypeName() << "'"
3315   Возвращает false
3318 Объявляет — const T& elem = get<T>(value);
3319 Объявляет — StringMatchResultListener elem_listener;
3320 Объявляет — const bool match = matcher_.MatchAndExplain(elem, &elem_listener);
3321 Операция — *listener << "whose value " << PrintToString(elem) << (match ? " matches" : " doesn't match")
3323 Вызывает PrintIfNotEmpty(elem_listener.str(), listener->stream())
3324 Возвращает match
```

<a id="sym-1820933"></a>

## testing::internal::variant_matcher::VariantMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3327 · function

```
void testing::internal::variant_matcher::VariantMatcher::DescribeTo(std::ostream * os) const
```

AST · строки 3327–3331

```
3328 Операция — *os << "is a variant<> with value of type '" << GetTypeName() << "' and the value "
3330 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820934"></a>

## testing::internal::variant_matcher::VariantMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3333 · function

```
void testing::internal::variant_matcher::VariantMatcher::DescribeNegationTo(std::ostream * os) const
```

AST · строки 3333–3337

```
3334 Операция — *os << "is a variant<> with value of type other than '" << GetTypeName() << "' or the value "
3336 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820935"></a>

## testing::internal::variant_matcher::VariantMatcher::GetTypeName

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3340 · function

```
std::string testing::internal::variant_matcher::VariantMatcher::GetTypeName()
```

AST с фрагментами · строки 3340–3346

```
3341 Ветка препроцессора — #if GTEST_HAS_RTTI
3342   Фрагмент с неоднозначным синтаксисом — GTEST_SUPPRESS_UNREACHABLE_CODE_WARNING_BELOW_( return internal::GetTypeName<T>())
3343   Операция — ;
3345 Возвращает "the element type"
```

<a id="sym-1820936"></a>

## testing::internal::any_cast_matcher::any_cast

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3357 · function

```
void testing::internal::any_cast_matcher::any_cast()
```

AST · строки 3357–3357

```
3357 Пустое тело функции.
```

<a id="sym-1820937"></a>

## testing::internal::any_cast_matcher::AnyCastMatcher::AnyCastMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3363 · function

```
testing::internal::any_cast_matcher::AnyCastMatcher::AnyCastMatcher(const::testing::Matcher<const T &> & matcher)
```

AST · строки 3363–3364

```
3364 Инициализирует — : matcher_(matcher)
3364 Пустое тело функции.
```

<a id="sym-1820938"></a>

## testing::internal::any_cast_matcher::AnyCastMatcher::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3367 · function

```
bool testing::internal::any_cast_matcher::AnyCastMatcher::MatchAndExplain(const AnyType & value,::testing::MatchResultListener * listener) const
```

AST · строки 3367–3386

```
3369 Если (!listener->IsInterested())
3370   Объявляет — const T* ptr = any_cast<T>(&value);
3371   Возвращает ptr != nullptr && matcher_.Matches(*ptr)
3374 Объявляет — const T* elem = any_cast<T>(&value);
3375 Если (elem == nullptr)
3376   Операция — *listener << "whose value is not of type '" << GetTypeName() << "'"
3377   Возвращает false
3380 Объявляет — StringMatchResultListener elem_listener;
3381 Объявляет — const bool match = matcher_.MatchAndExplain(*elem, &elem_listener);
3382 Операция — *listener << "whose value " << PrintToString(*elem) << (match ? " matches" : " doesn't match")
3384 Вызывает PrintIfNotEmpty(elem_listener.str(), listener->stream())
3385 Возвращает match
```

<a id="sym-1820939"></a>

## testing::internal::any_cast_matcher::AnyCastMatcher::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3388 · function

```
void testing::internal::any_cast_matcher::AnyCastMatcher::DescribeTo(std::ostream * os) const
```

AST · строки 3388–3392

```
3389 Операция — *os << "is an 'any' type with value of type '" << GetTypeName() << "' and the value "
3391 Вызывает matcher_.DescribeTo(os)
```

<a id="sym-1820940"></a>

## testing::internal::any_cast_matcher::AnyCastMatcher::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3394 · function

```
void testing::internal::any_cast_matcher::AnyCastMatcher::DescribeNegationTo(std::ostream * os) const
```

AST · строки 3394–3398

```
3395 Операция — *os << "is an 'any' type with value of type other than '" << GetTypeName() << "' or the value "
3397 Вызывает matcher_.DescribeNegationTo(os)
```

<a id="sym-1820941"></a>

## testing::internal::any_cast_matcher::AnyCastMatcher::GetTypeName

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3401 · function

```
std::string testing::internal::any_cast_matcher::AnyCastMatcher::GetTypeName()
```

AST с фрагментами · строки 3401–3407

```
3402 Ветка препроцессора — #if GTEST_HAS_RTTI
3403   Фрагмент с неоднозначным синтаксисом — GTEST_SUPPRESS_UNREACHABLE_CODE_WARNING_BELOW_( return internal::GetTypeName<T>())
3404   Операция — ;
3406 Возвращает "the element type"
```

<a id="sym-1820942"></a>

## testing::internal::ArgsMatcherImpl::ArgsMatcherImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3424 · function

```
testing::internal::ArgsMatcherImpl::ArgsMatcherImpl(const InnerMatcher & inner_matcher)
```

AST · строки 3424–3425

```
3425 Инициализирует — : inner_matcher_(SafeMatcherCast<const SelectedArgs&>(inner_matcher))
3425 Пустое тело функции.
```

<a id="sym-1820943"></a>

## testing::internal::ArgsMatcherImpl::MatchAndExplain

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3427 · function

```
bool testing::internal::ArgsMatcherImpl::MatchAndExplain(ArgsTuple args,MatchResultListener * listener) const
```

AST · строки 3427–3443

```
3430 Операция — (void)args
3431 Объявляет — const SelectedArgs& selected_args = std::forward_as_tuple(std::get<k>(args)...);
3433 Если (!listener->IsInterested())
3433   Возвращает inner_matcher_.Matches(selected_args)
3435 Вызывает PrintIndices(listener->stream())
3436 Операция — *listener << "are " << PrintToString(selected_args)
3438 Объявляет — StringMatchResultListener inner_listener;
3439 Объявляет — const bool match = inner_matcher_.MatchAndExplain(selected_args, &inner_listener);
3441 Вызывает PrintIfNotEmpty(inner_listener.str(), listener->stream())
3442 Возвращает match
```

<a id="sym-1820944"></a>

## testing::internal::ArgsMatcherImpl::DescribeTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3445 · function

```
void testing::internal::ArgsMatcherImpl::DescribeTo(::std::ostream * os) const
```

AST · строки 3445–3449

```
3446 Операция — *os << "are a tuple "
3447 Вызывает PrintIndices(os)
3448 Вызывает inner_matcher_.DescribeTo(os)
```

<a id="sym-1820945"></a>

## testing::internal::ArgsMatcherImpl::DescribeNegationTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3451 · function

```
void testing::internal::ArgsMatcherImpl::DescribeNegationTo(::std::ostream * os) const
```

AST · строки 3451–3455

```
3452 Операция — *os << "are a tuple "
3453 Вызывает PrintIndices(os)
3454 Вызывает inner_matcher_.DescribeNegationTo(os)
```

<a id="sym-1820946"></a>

## testing::internal::ArgsMatcherImpl::PrintIndices

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3459 · function

```
void testing::internal::ArgsMatcherImpl::PrintIndices(::std::ostream * os)
```

AST · строки 3459–3467

```
3460 Операция — *os << "whose fields ("
3461 Объявляет — const char* sep = "";
3463 Операция — (void)sep
3464 Объявляет — const char* dummy[] = {"", (*os << sep << "#" << k, sep = ", ")...};
3465 Операция — (void)dummy
3466 Операция — *os << ") "
```

<a id="sym-1820947"></a>

## testing::internal::ArgsMatcher::ArgsMatcher

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3475 · function

```
testing::internal::ArgsMatcher::ArgsMatcher(InnerMatcher inner_matcher)
```

AST · строки 3475–3476

```
3476 Инициализирует — : inner_matcher_(std::move(inner_matcher))
3476 Пустое тело функции.
```

<a id="sym-1820948"></a>

## testing::internal::ArgsMatcher::operator Matcher<ArgsTuple>

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3479 · function

```
testing::internal::ArgsMatcher::operator Matcher<ArgsTuple>() const
```

Границы Ctags · строки 3479–3481

```
3480 Возвращает MakeMatcher(new ArgsMatcherImpl<ArgsTuple, k...>(inner_matcher_))
```

<a id="sym-1820949"></a>

## testing::ElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3507 · function

```
internal::ElementsAreArrayMatcher<typename::std::iterator_traits<Iter>::value_type> testing::ElementsAreArray(Iter first,Iter last)
```

AST · строки 3507–3510

```
3508 Операция — typedef typename ::std::iterator_traits<Iter>::value_type T;
3509 Возвращает internal::ElementsAreArrayMatcher<T>(first, last)
```

<a id="sym-1820950"></a>

## testing::ElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3513 · function

```
internal::ElementsAreArrayMatcher<T> testing::ElementsAreArray(const T * pointer,size_t count)
```

Возвращает результат ElementsAreArray с аргументами pointer, pointer + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3513–3516

```
3515 Возвращает ElementsAreArray(pointer, pointer + count)
```

<a id="sym-1820951"></a>

## testing::ElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3519 · function

```
internal::ElementsAreArrayMatcher<T> testing::ElementsAreArray(const T (& array)[N])
```

Возвращает результат ElementsAreArray с аргументами array, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3519–3522

```
3521 Возвращает ElementsAreArray(array, N)
```

<a id="sym-1820952"></a>

## testing::ElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3526 · function

```
internal::ElementsAreArrayMatcher<typename Container::value_type> testing::ElementsAreArray(const Container & container)
```

AST · строки 3526–3528

```
3527 Возвращает ElementsAreArray(container.begin(), container.end())
```

<a id="sym-1820953"></a>

## testing::ElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3532 · function

```
internal::ElementsAreArrayMatcher<T> testing::ElementsAreArray(::std::initializer_list<T> xs)
```

AST · строки 3532–3534

```
3533 Возвращает ElementsAreArray(xs.begin(), xs.end())
```

<a id="sym-1820954"></a>

## testing::UnorderedElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3552 · function

```
internal::UnorderedElementsAreArrayMatcher<typename::std::iterator_traits<Iter>::value_type> testing::UnorderedElementsAreArray(Iter first,Iter last)
```

AST · строки 3552–3556

```
3553 Операция — typedef typename ::std::iterator_traits<Iter>::value_type T;
3554 Возвращает internal::UnorderedElementsAreArrayMatcher<T>( internal::UnorderedMatcherRequire::ExactMatch, first, last)
```

<a id="sym-1820955"></a>

## testing::UnorderedElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3560 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::UnorderedElementsAreArray(const T * pointer,size_t count)
```

Возвращает результат UnorderedElementsAreArray с аргументами pointer, pointer + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3560–3562

```
3561 Возвращает UnorderedElementsAreArray(pointer, pointer + count)
```

<a id="sym-1820956"></a>

## testing::UnorderedElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3566 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::UnorderedElementsAreArray(const T (& array)[N])
```

Возвращает результат UnorderedElementsAreArray с аргументами array, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3566–3568

```
3567 Возвращает UnorderedElementsAreArray(array, N)
```

<a id="sym-1820957"></a>

## testing::UnorderedElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3573 · function

```
internal::UnorderedElementsAreArrayMatcher<typename Container::value_type> testing::UnorderedElementsAreArray(const Container & container)
```

AST · строки 3573–3575

```
3574 Возвращает UnorderedElementsAreArray(container.begin(), container.end())
```

<a id="sym-1820958"></a>

## testing::UnorderedElementsAreArray

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3579 · function

```
internal::UnorderedElementsAreArrayMatcher<T> testing::UnorderedElementsAreArray(::std::initializer_list<T> xs)
```

AST · строки 3579–3581

```
3580 Возвращает UnorderedElementsAreArray(xs.begin(), xs.end())
```

<a id="sym-1820959"></a>

## testing::A

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3595 · function

```
Matcher<T> testing::A()
```

AST · строки 3595–3597

```
3596 Возвращает Matcher<T>(new internal::AnyMatcherImpl<T>())
```

<a id="sym-1820960"></a>

## testing::An

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3601 · function

```
Matcher<T> testing::An()
```

AST · строки 3601–3601

```
3601 Возвращает A<T>()
```

<a id="sym-1820961"></a>

## testing::internal::MatcherCastImpl::CastImpl

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3604 · function

```
Matcher<T> testing::internal::MatcherCastImpl::CastImpl(const M & value,std::false_type,std::false_type)
```

Возвращает результат Eq с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3604–3608

```
3607 Возвращает Eq(value)
```

<a id="sym-1820962"></a>

## testing::IsNull

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3611 · function

```
PolymorphicMatcher<internal::IsNullMatcher> testing::IsNull()
```

AST · строки 3611–3613

```
3612 Возвращает MakePolymorphicMatcher(internal::IsNullMatcher())
```

<a id="sym-1820963"></a>

## testing::NotNull

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3618 · function

```
PolymorphicMatcher<internal::NotNullMatcher> testing::NotNull()
```

AST · строки 3618–3620

```
3619 Возвращает MakePolymorphicMatcher(internal::NotNullMatcher())
```

<a id="sym-1820964"></a>

## testing::Ref

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3625 · function

```
internal::RefMatcher<T &> testing::Ref(T & x)
```

AST · строки 3625–3627

```
3626 Возвращает internal::RefMatcher<T&>(x)
```

<a id="sym-1820965"></a>

## testing::DoubleEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3631 · function

```
internal::FloatingEqMatcher<double> testing::DoubleEq(double rhs)
```

AST · строки 3631–3633

```
3632 Возвращает internal::FloatingEqMatcher<double>(rhs, false)
```

<a id="sym-1820966"></a>

## testing::NanSensitiveDoubleEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3637 · function

```
internal::FloatingEqMatcher<double> testing::NanSensitiveDoubleEq(double rhs)
```

AST · строки 3637–3639

```
3638 Возвращает internal::FloatingEqMatcher<double>(rhs, true)
```

<a id="sym-1820967"></a>

## testing::DoubleNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3644 · function

```
internal::FloatingEqMatcher<double> testing::DoubleNear(double rhs,double max_abs_error)
```

AST · строки 3644–3647

```
3646 Возвращает internal::FloatingEqMatcher<double>(rhs, false, max_abs_error)
```

<a id="sym-1820968"></a>

## testing::NanSensitiveDoubleNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3652 · function

```
internal::FloatingEqMatcher<double> testing::NanSensitiveDoubleNear(double rhs,double max_abs_error)
```

AST · строки 3652–3655

```
3654 Возвращает internal::FloatingEqMatcher<double>(rhs, true, max_abs_error)
```

<a id="sym-1820969"></a>

## testing::FloatEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3659 · function

```
internal::FloatingEqMatcher<float> testing::FloatEq(float rhs)
```

AST · строки 3659–3661

```
3660 Возвращает internal::FloatingEqMatcher<float>(rhs, false)
```

<a id="sym-1820970"></a>

## testing::NanSensitiveFloatEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3665 · function

```
internal::FloatingEqMatcher<float> testing::NanSensitiveFloatEq(float rhs)
```

AST · строки 3665–3667

```
3666 Возвращает internal::FloatingEqMatcher<float>(rhs, true)
```

<a id="sym-1820971"></a>

## testing::FloatNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3672 · function

```
internal::FloatingEqMatcher<float> testing::FloatNear(float rhs,float max_abs_error)
```

AST · строки 3672–3675

```
3674 Возвращает internal::FloatingEqMatcher<float>(rhs, false, max_abs_error)
```

<a id="sym-1820972"></a>

## testing::NanSensitiveFloatNear

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3680 · function

```
internal::FloatingEqMatcher<float> testing::NanSensitiveFloatNear(float rhs,float max_abs_error)
```

AST · строки 3680–3683

```
3682 Возвращает internal::FloatingEqMatcher<float>(rhs, true, max_abs_error)
```

<a id="sym-1820973"></a>

## testing::Pointee

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3688 · function

```
internal::PointeeMatcher<InnerMatcher> testing::Pointee(const InnerMatcher & inner_matcher)
```

AST · строки 3688–3691

```
3690 Возвращает internal::PointeeMatcher<InnerMatcher>(inner_matcher)
```

<a id="sym-1820974"></a>

## testing::WhenDynamicCastTo

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3702 · function

```
PolymorphicMatcher<internal::WhenDynamicCastToMatcher<To>> testing::WhenDynamicCastTo(const Matcher<To> & inner_matcher)
```

AST · строки 3702–3705

```
3703 Возвращает MakePolymorphicMatcher( internal::WhenDynamicCastToMatcher<To>(inner_matcher))
```

<a id="sym-1820975"></a>

## testing::Field

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3714 · function

```
PolymorphicMatcher<internal::FieldMatcher<Class,FieldType>> testing::Field(FieldType Class::* field,const FieldMatcher & matcher)
```

Границы Ctags · строки 3714–3723

```
3716 Возвращает MakePolymorphicMatcher( internal::FieldMatcher<Class, FieldType>( field, MatcherCast<const FieldType&>(matcher)))
```

<a id="sym-1820976"></a>

## testing::Field

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3728 · function

```
PolymorphicMatcher<internal::FieldMatcher<Class,FieldType>> testing::Field(const std::string & field_name,FieldType Class::* field,const FieldMatcher & matcher)
```

AST · строки 3728–3733

```
3731 Возвращает MakePolymorphicMatcher(internal::FieldMatcher<Class, FieldType>( field_name, field, MatcherCast<const FieldType&>(matcher)))
```

<a id="sym-1820977"></a>

## testing::Property

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3742 · function

```
PolymorphicMatcher<internal::PropertyMatcher<Class,PropertyType,PropertyType (Class::*)()const>> testing::Property(PropertyType (Class::* property)()const,const PropertyMatcher & matcher)
```

AST с фрагментами · строки 3742–3752

```
3744 Возвращает MakePolymorphicMatcher( internal::PropertyMatcher<Class, PropertyType, PropertyType (Class::*)() const>( property, MatcherCast<const PropertyType&>(matcher)))
```

<a id="sym-1820978"></a>

## testing::Property

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3759 · function

```
PolymorphicMatcher<internal::PropertyMatcher<Class,PropertyType,PropertyType (Class::*)()const>> testing::Property(const std::string & property_name,PropertyType (Class::* property)()const,const PropertyMatcher & matcher)
```

AST с фрагментами · строки 3759–3766

```
3762 Возвращает MakePolymorphicMatcher( internal::PropertyMatcher<Class, PropertyType, PropertyType (Class::*)() const>( property_name, property, MatcherCast<const PropertyType&>(matcher)))
```

<a id="sym-1820979"></a>

## testing::Property

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3772 · function

```
PolymorphicMatcher<internal::PropertyMatcher<Class,PropertyType,PropertyType (Class::*)()const &>> testing::Property(PropertyType (Class::* property)()const &,const PropertyMatcher & matcher)
```

AST с фрагментами · строки 3772–3778

```
3774 Возвращает MakePolymorphicMatcher( internal::PropertyMatcher<Class, PropertyType, PropertyType (Class::*)() const&>( property, MatcherCast<const PropertyType&>(matcher)))
```

<a id="sym-1820980"></a>

## testing::Property

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3784 · function

```
PolymorphicMatcher<internal::PropertyMatcher<Class,PropertyType,PropertyType (Class::*)()const &>> testing::Property(const std::string & property_name,PropertyType (Class::* property)()const &,const PropertyMatcher & matcher)
```

AST с фрагментами · строки 3784–3791

```
3787 Возвращает MakePolymorphicMatcher( internal::PropertyMatcher<Class, PropertyType, PropertyType (Class::*)() const&>( property_name, property, MatcherCast<const PropertyType&>(matcher)))
```

<a id="sym-1820981"></a>

## testing::ResultOf

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3802 · function

```
internal::ResultOfMatcher<Callable,InnerMatcher> testing::ResultOf(Callable callable,InnerMatcher matcher)
```

AST · строки 3802–3806

```
3804 Возвращает internal::ResultOfMatcher<Callable, InnerMatcher>( std::move(callable), std::move(matcher))
```

<a id="sym-1820982"></a>

## testing::StrEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3811 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::string>> testing::StrEq(const std::string & str)
```

AST · строки 3811–3815

```
3813 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::string>(str, true, true))
```

<a id="sym-1820983"></a>

## testing::StrNe

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3818 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::string>> testing::StrNe(const std::string & str)
```

AST · строки 3818–3822

```
3820 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::string>(str, false, true))
```

<a id="sym-1820984"></a>

## testing::StrCaseEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3825 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::string>> testing::StrCaseEq(const std::string & str)
```

AST · строки 3825–3829

```
3827 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::string>(str, true, false))
```

<a id="sym-1820985"></a>

## testing::StrCaseNe

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3832 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::string>> testing::StrCaseNe(const std::string & str)
```

AST · строки 3832–3836

```
3834 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::string>(str, false, false))
```

<a id="sym-1820986"></a>

## testing::HasSubstr

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3840 · function

```
PolymorphicMatcher<internal::HasSubstrMatcher<std::string>> testing::HasSubstr(const std::string & substring)
```

AST · строки 3840–3844

```
3842 Возвращает MakePolymorphicMatcher( internal::HasSubstrMatcher<std::string>(substring))
```

<a id="sym-1820987"></a>

## testing::StartsWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3847 · function

```
PolymorphicMatcher<internal::StartsWithMatcher<std::string>> testing::StartsWith(const std::string & prefix)
```

AST · строки 3847–3851

```
3849 Возвращает MakePolymorphicMatcher( internal::StartsWithMatcher<std::string>(prefix))
```

<a id="sym-1820988"></a>

## testing::EndsWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3854 · function

```
PolymorphicMatcher<internal::EndsWithMatcher<std::string>> testing::EndsWith(const std::string & suffix)
```

AST · строки 3854–3857

```
3856 Возвращает MakePolymorphicMatcher(internal::EndsWithMatcher<std::string>(suffix))
```

<a id="sym-1820989"></a>

## testing::StrEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3863 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::wstring>> testing::StrEq(const std::wstring & str)
```

AST · строки 3863–3867

```
3865 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::wstring>(str, true, true))
```

<a id="sym-1820990"></a>

## testing::StrNe

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3870 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::wstring>> testing::StrNe(const std::wstring & str)
```

AST · строки 3870–3874

```
3872 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::wstring>(str, false, true))
```

<a id="sym-1820991"></a>

## testing::StrCaseEq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3878 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::wstring>> testing::StrCaseEq(const std::wstring & str)
```

AST · строки 3878–3881

```
3879 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::wstring>(str, true, false))
```

<a id="sym-1820992"></a>

## testing::StrCaseNe

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3885 · function

```
PolymorphicMatcher<internal::StrEqualityMatcher<std::wstring>> testing::StrCaseNe(const std::wstring & str)
```

AST · строки 3885–3888

```
3886 Возвращает MakePolymorphicMatcher( internal::StrEqualityMatcher<std::wstring>(str, false, false))
```

<a id="sym-1820993"></a>

## testing::HasSubstr

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3892 · function

```
PolymorphicMatcher<internal::HasSubstrMatcher<std::wstring>> testing::HasSubstr(const std::wstring & substring)
```

AST · строки 3892–3896

```
3894 Возвращает MakePolymorphicMatcher( internal::HasSubstrMatcher<std::wstring>(substring))
```

<a id="sym-1820994"></a>

## testing::StartsWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3900 · function

```
PolymorphicMatcher<internal::StartsWithMatcher<std::wstring>> testing::StartsWith(const std::wstring & prefix)
```

AST · строки 3900–3903

```
3901 Возвращает MakePolymorphicMatcher( internal::StartsWithMatcher<std::wstring>(prefix))
```

<a id="sym-1820995"></a>

## testing::EndsWith

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3906 · function

```
PolymorphicMatcher<internal::EndsWithMatcher<std::wstring>> testing::EndsWith(const std::wstring & suffix)
```

AST · строки 3906–3910

```
3908 Возвращает MakePolymorphicMatcher( internal::EndsWithMatcher<std::wstring>(suffix))
```

<a id="sym-1820996"></a>

## testing::Eq

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3916 · function

```
internal::Eq2Matcher testing::Eq()
```

Возвращает результат internal::Eq2Matcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3916–3916

```
3916 Возвращает internal::Eq2Matcher()
```

<a id="sym-1820997"></a>

## testing::Ge

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3920 · function

```
internal::Ge2Matcher testing::Ge()
```

Возвращает результат internal::Ge2Matcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3920–3920

```
3920 Возвращает internal::Ge2Matcher()
```

<a id="sym-1820998"></a>

## testing::Gt

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3924 · function

```
internal::Gt2Matcher testing::Gt()
```

Возвращает результат internal::Gt2Matcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3924–3924

```
3924 Возвращает internal::Gt2Matcher()
```

<a id="sym-1820999"></a>

## testing::Le

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3928 · function

```
internal::Le2Matcher testing::Le()
```

Возвращает результат internal::Le2Matcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3928–3928

```
3928 Возвращает internal::Le2Matcher()
```

<a id="sym-1821000"></a>

## testing::Lt

Source/ThirdParty/GoogleTest/include/gmock/gmock-matchers.h, строка 3932 · function

```
internal::Lt2Matcher testing::Lt()
```

Возвращает результат internal::Lt2Matcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3932–3932

```
3932 Возвращает internal::Lt2Matcher()
```

