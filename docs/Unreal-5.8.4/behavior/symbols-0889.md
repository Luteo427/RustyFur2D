# Записи 888001–889000

[По модулям](README.md) · [Предыдущий том](symbols-0888.md) · [Следующий том](symbols-0890.md)

<a id="sym-888001"></a>

## vrpn_Shared_String::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 484 · prototype

```
vrpn_Shared_String & vrpn_Shared_String::operator =(const char * newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-888002"></a>

## vrpn_Shared_String::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 487 · prototype

```
vrpn_Shared_String & vrpn_Shared_String::set(const char * newValue,timeval when)
```

Реализация для этой записи пока не установлена.

<a id="sym-888003"></a>

## vrpn_Shared_String::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 490 · prototype

```
void vrpn_Shared_String::register_handler(vrpnSharedStringCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888004"></a>

## vrpn_Shared_String::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 491 · prototype

```
void vrpn_Shared_String::unregister_handler(vrpnSharedStringCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888005"></a>

## vrpn_Shared_String::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 492 · prototype

```
void vrpn_Shared_String::register_handler(vrpnTimedSharedStringCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888006"></a>

## vrpn_Shared_String::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 493 · prototype

```
void vrpn_Shared_String::unregister_handler(vrpnTimedSharedStringCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888007"></a>

## vrpn_Shared_String::setSerializerPolicy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 498 · prototype

```
void vrpn_Shared_String::setSerializerPolicy(vrpn_SerializerPolicy policy=vrpn_ACCEPT,vrpnSharedStringSerializerPolicy f=NULL,void * userdata=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-888008"></a>

## vrpn_Shared_String::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 527 · prototype

```
vrpn_Shared_String & vrpn_Shared_String::set(const char *,timeval,vrpn_bool isLocalSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-888009"></a>

## vrpn_Shared_String::shouldAcceptUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 529 · prototype

```
vrpn_bool vrpn_Shared_String::shouldAcceptUpdate(const char * newValue,timeval when,vrpn_bool isLocalSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-888010"></a>

## vrpn_Shared_String::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 532 · prototype

```
void vrpn_Shared_String::sendUpdate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888011"></a>

## vrpn_Shared_String::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 533 · prototype

```
void vrpn_Shared_String::sendUpdate(const char * newValue,timeval when)
```

Реализация для этой записи пока не установлена.

<a id="sym-888012"></a>

## vrpn_Shared_String::encode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 534 · prototype

```
void vrpn_Shared_String::encode(char ** buffer,vrpn_int32 * len,const char * newValue,timeval when) const
```

Реализация для этой записи пока не установлена.

<a id="sym-888013"></a>

## vrpn_Shared_String::decode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 536 · prototype

```
void vrpn_Shared_String::decode(const char ** buffer,vrpn_int32 * len,char * newValue,timeval * when) const
```

Реализация для этой записи пока не установлена.

<a id="sym-888014"></a>

## vrpn_Shared_String::yankCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 539 · prototype

```
int vrpn_Shared_String::yankCallbacks(vrpn_bool isLocal)
```

Реализация для этой записи пока не установлена.

<a id="sym-888015"></a>

## vrpn_Shared_String::handleUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 542 · prototype

```
int vrpn_Shared_String::handleUpdate(vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-888016"></a>

## vrpn_Shared_String::handle_lamportUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 543 · prototype

```
int VRPN_CALLBACK vrpn_Shared_String::handle_lamportUpdate(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-888017"></a>

## vrpn_Shared_String_Server::vrpn_Shared_String_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 549 · prototype

```
vrpn_Shared_String_Server::vrpn_Shared_String_Server(const char * name,const char * defaultValue=NULL,vrpn_int32 defaultMode=VRPN_SO_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-888018"></a>

## vrpn_Shared_String_Server::~vrpn_Shared_String_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 551 · prototype

```
vrpn_Shared_String_Server::~vrpn_Shared_String_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888019"></a>

## vrpn_Shared_String_Server::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 553 · prototype

```
vrpn_Shared_String_Server & vrpn_Shared_String_Server::operator =(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888020"></a>

## vrpn_Shared_String_Server::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 555 · prototype

```
void vrpn_Shared_String_Server::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888021"></a>

## vrpn_Shared_String_Remote::vrpn_Shared_String_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 563 · prototype

```
vrpn_Shared_String_Remote::vrpn_Shared_String_Remote(const char * name,const char * defaultValue=NULL,vrpn_int32 defaultMode=VRPN_SO_DEFAULT)
```

Вхождение вызова · строки 563–564

```
563 В теле другой функции вызывается vrpn_Shared_String_Remote(const char *name, const char *defaultValue = NULL, vrpn_int32 defaultMode = VRPN_SO_DEFAULT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888022"></a>

## vrpn_Shared_String_Remote::~vrpn_Shared_String_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 565 · prototype

```
vrpn_Shared_String_Remote::~vrpn_Shared_String_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888023"></a>

## vrpn_Shared_String_Remote::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 567 · prototype

```
vrpn_Shared_String_Remote & vrpn_Shared_String_Remote::operator =(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888024"></a>

## vrpn_Shared_String_Remote::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 569 · prototype

```
void vrpn_Shared_String_Remote::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888025"></a>

## _vrpn_PoseDef::_vrpn_PoseDef

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 29 · function

```
_vrpn_PoseDef::_vrpn_PoseDef()
```

AST · строки 29–34

```
31 Записывает в position[0] значение position[1] = position[2] = 0.0
32 Записывает в orientation[0] значение orientation[1] = orientation[2] = 0.0
33 Записывает в orientation[3] значение 1.0
```

<a id="sym-888026"></a>

## _vrpn_SoundDef::_vrpn_SoundDef

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 51 · function

```
_vrpn_SoundDef::_vrpn_SoundDef()
```

AST · строки 51–63

```
52 Инициализирует — : max_front_dist(0) , min_front_dist(0) , max_back_dist(0) , min_back_dist(0) , cone_inner_angle(0) , cone_outer_angle(0) , cone_gain(0) , dopler_scale(0) , equalization_val(0) , pitch(0) , volume(0)
63 Записывает в velocity[0] значение velocity[1] = velocity[2] = velocity[3] = 0.0
```

<a id="sym-888027"></a>

## vrpn_Sound::vrpn_Sound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 99 · prototype

```
vrpn_Sound::vrpn_Sound(const char * name,vrpn_Connection * c)
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается vrpn_Sound(const char *name, vrpn_Connection *c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888028"></a>

## vrpn_Sound::~vrpn_Sound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 100 · prototype

```
vrpn_Sound::~vrpn_Sound()
```

Реализация для этой записи пока не установлена.

<a id="sym-888029"></a>

## vrpn_Sound::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 139 · prototype

```
int vrpn_Sound::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888030"></a>

## vrpn_Sound::encodeSound_local

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 148 · prototype

```
vrpn_int32 vrpn_Sound::encodeSound_local(const char * filename,const vrpn_SoundID id,const vrpn_SoundDef soundDef,char ** buf)
```

Комментарий исходника

```
Note encodeSound allocates space dynamically for buf, it is your
responsibility to free it up
```

<a id="sym-888031"></a>

## vrpn_Sound::decodeSound_local

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 152 · prototype

```
vrpn_int32 vrpn_Sound::decodeSound_local(const char * buf,char ** filename,vrpn_SoundID * id,vrpn_SoundDef * soundDef,const int payload)
```

Комментарий исходника

```
Note decodeSound allocates space dynamically for filename, it is your
responsibility to free it up
```

<a id="sym-888032"></a>

## vrpn_Sound::encodeSound_remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 157 · prototype

```
vrpn_int32 vrpn_Sound::encodeSound_remote(const char * filename,const vrpn_SoundID id,char ** buf)
```

Комментарий исходника

```
These two are not supported yet!
```

<a id="sym-888033"></a>

## vrpn_Sound::decodeSound_remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 159 · prototype

```
vrpn_int32 vrpn_Sound::decodeSound_remote(const char * buf,char ** filename,vrpn_SoundID * id,const int payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-888034"></a>

## vrpn_Sound::encodeSoundID

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 162 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundID(const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888035"></a>

## vrpn_Sound::decodeSoundID

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 163 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundID(const char * buf,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888036"></a>

## vrpn_Sound::encodeSoundDef

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 164 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundDef(const vrpn_SoundDef sound,const vrpn_SoundID id,const vrpn_int32 repeat,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888037"></a>

## vrpn_Sound::decodeSoundDef

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 166 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundDef(const char * buf,vrpn_SoundDef * sound,vrpn_SoundID * id,vrpn_int32 * repeat)
```

Реализация для этой записи пока не установлена.

<a id="sym-888038"></a>

## vrpn_Sound::encodeSoundPlay

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 168 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundPlay(const vrpn_SoundID id,const vrpn_int32 repeat,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888039"></a>

## vrpn_Sound::decodeSoundPlay

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 170 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundPlay(const char * buf,vrpn_SoundID * id,vrpn_int32 * repeat)
```

Реализация для этой записи пока не установлена.

<a id="sym-888040"></a>

## vrpn_Sound::encodeListenerVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 172 · prototype

```
vrpn_int32 vrpn_Sound::encodeListenerVelocity(const vrpn_float64 * velocity,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888041"></a>

## vrpn_Sound::decodeListenerVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 173 · prototype

```
vrpn_int32 vrpn_Sound::decodeListenerVelocity(const char * buf,vrpn_float64 * velocity)
```

Реализация для этой записи пока не установлена.

<a id="sym-888042"></a>

## vrpn_Sound::encodeListenerPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 174 · prototype

```
vrpn_int32 vrpn_Sound::encodeListenerPose(const vrpn_PoseDef pose,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888043"></a>

## vrpn_Sound::decodeListenerPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 175 · prototype

```
vrpn_int32 vrpn_Sound::decodeListenerPose(const char * buf,vrpn_PoseDef * pose)
```

Реализация для этой записи пока не установлена.

<a id="sym-888044"></a>

## vrpn_Sound::encodeSoundPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 177 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundPose(const vrpn_PoseDef pose,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888045"></a>

## vrpn_Sound::decodeSoundPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 179 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundPose(const char * buf,vrpn_PoseDef * pose,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888046"></a>

## vrpn_Sound::encodeSoundVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 181 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundVelocity(const vrpn_float64 * velocity,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888047"></a>

## vrpn_Sound::decodeSoundVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 183 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundVelocity(const char * buf,vrpn_float64 * velocity,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888048"></a>

## vrpn_Sound::encodeSoundDistInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 185 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundDistInfo(const vrpn_float64 min_back,const vrpn_float64 max_back,const vrpn_float64 min_front,const vrpn_float64 max_front,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888049"></a>

## vrpn_Sound::decodeSoundDistInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 190 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundDistInfo(const char * buf,vrpn_float64 * min_back,vrpn_float64 * max_back,vrpn_float64 * min_front,vrpn_float64 * max_front,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888050"></a>

## vrpn_Sound::encodeSoundConeInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 194 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundConeInfo(const vrpn_float64 cone_inner_angle,const vrpn_float64 cone_outer_angle,const vrpn_float64 cone_gain,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888051"></a>

## vrpn_Sound::decodeSoundConeInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 198 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundConeInfo(const char * buf,vrpn_float64 * cone_inner_angle,vrpn_float64 * cone_outer_angle,vrpn_float64 * cone_gain,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888052"></a>

## vrpn_Sound::encodeSoundDoplerScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 202 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundDoplerScale(const vrpn_float64 doplerfactor,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888053"></a>

## vrpn_Sound::decodeSoundDoplerScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 204 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundDoplerScale(const char * buf,vrpn_float64 * doplerfactor,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888054"></a>

## vrpn_Sound::encodeSoundEqFactor

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 207 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundEqFactor(const vrpn_float64 eqfactor,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888055"></a>

## vrpn_Sound::decodeSoundEqFactor

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 209 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundEqFactor(const char * buf,vrpn_float64 * eqfactor,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888056"></a>

## vrpn_Sound::encodeSoundPitch

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 211 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundPitch(const vrpn_float64 pitch,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888057"></a>

## vrpn_Sound::decodeSoundPitch

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 213 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundPitch(const char * buf,vrpn_float64 * pitch,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888058"></a>

## vrpn_Sound::encodeSoundVolume

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 215 · prototype

```
vrpn_int32 vrpn_Sound::encodeSoundVolume(const vrpn_float64 volume,const vrpn_SoundID id,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888059"></a>

## vrpn_Sound::decodeSoundVolume

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 217 · prototype

```
vrpn_int32 vrpn_Sound::decodeSoundVolume(const char * buf,vrpn_float64 * volume,vrpn_SoundID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888060"></a>

## vrpn_Sound::encodeLoadModel_local

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 220 · prototype

```
vrpn_int32 vrpn_Sound::encodeLoadModel_local(const char * filename,char ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888061"></a>

## vrpn_Sound::decodeLoadModel_local

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 221 · prototype

```
vrpn_int32 vrpn_Sound::decodeLoadModel_local(const char * buf,char ** filename,const int payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-888062"></a>

## vrpn_Sound::encodeLoadModel_remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 225 · prototype

```
vrpn_int32 vrpn_Sound::encodeLoadModel_remote(const char * filename,char ** buf)
```

Комментарий исходника

```
Remote stuff not supported yet!
```

<a id="sym-888063"></a>

## vrpn_Sound::decodeLoadModel_remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 226 · prototype

```
vrpn_int32 vrpn_Sound::decodeLoadModel_remote(const char * buf,char ** filename,const int payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-888064"></a>

## vrpn_Sound::encodeLoadPolyQuad

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 229 · prototype

```
vrpn_int32 vrpn_Sound::encodeLoadPolyQuad(const vrpn_QuadDef quad,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888065"></a>

## vrpn_Sound::decodeLoadPolyQuad

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 230 · prototype

```
vrpn_int32 vrpn_Sound::decodeLoadPolyQuad(const char * buf,vrpn_QuadDef * quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-888066"></a>

## vrpn_Sound::encodeLoadPolyTri

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 231 · prototype

```
vrpn_int32 vrpn_Sound::encodeLoadPolyTri(const vrpn_TriDef tri,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888067"></a>

## vrpn_Sound::decodeLoadPolyTri

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 232 · prototype

```
vrpn_int32 vrpn_Sound::decodeLoadPolyTri(const char * buf,vrpn_TriDef * tri)
```

Реализация для этой записи пока не установлена.

<a id="sym-888068"></a>

## vrpn_Sound::encodeLoadMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 233 · prototype

```
vrpn_int32 vrpn_Sound::encodeLoadMaterial(const vrpn_int32 id,const vrpn_MaterialDef material,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888069"></a>

## vrpn_Sound::decodeLoadMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 235 · prototype

```
vrpn_int32 vrpn_Sound::decodeLoadMaterial(const char * buf,vrpn_MaterialDef * material,vrpn_int32 * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888070"></a>

## vrpn_Sound::encodeSetQuadVert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 237 · prototype

```
vrpn_int32 vrpn_Sound::encodeSetQuadVert(const vrpn_float64 vertices[4][3],const vrpn_int32 tag,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888071"></a>

## vrpn_Sound::decodeSetQuadVert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 239 · prototype

```
vrpn_int32 vrpn_Sound::decodeSetQuadVert(const char * buf,vrpn_float64 (* vertices)[4][3],vrpn_int32 * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-888072"></a>

## vrpn_Sound::encodeSetTriVert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 242 · prototype

```
vrpn_int32 vrpn_Sound::encodeSetTriVert(const vrpn_float64 vertices[3][3],const vrpn_int32 tag,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888073"></a>

## vrpn_Sound::decodeSetTriVert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 244 · prototype

```
vrpn_int32 vrpn_Sound::decodeSetTriVert(const char * buf,vrpn_float64 (* vertices)[3][3],vrpn_int32 * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-888074"></a>

## vrpn_Sound::encodeSetPolyOF

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 246 · prototype

```
vrpn_int32 vrpn_Sound::encodeSetPolyOF(const vrpn_float64 openingfactor,const vrpn_int32 tag,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888075"></a>

## vrpn_Sound::decodeSetPolyOF

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 248 · prototype

```
vrpn_int32 vrpn_Sound::decodeSetPolyOF(const char * buf,vrpn_float64 * openingfactor,vrpn_int32 * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-888076"></a>

## vrpn_Sound::encodeSetPolyMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 250 · prototype

```
vrpn_int32 vrpn_Sound::encodeSetPolyMaterial(const char * material,const vrpn_int32 tag,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888077"></a>

## vrpn_Sound::decodeSetPolyMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 252 · prototype

```
vrpn_int32 vrpn_Sound::decodeSetPolyMaterial(const char * buf,char ** material,vrpn_int32 * tag,const int payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-888078"></a>

## vrpn_Sound_Client::vrpn_Sound_Client

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 259 · prototype

```
vrpn_Sound_Client::vrpn_Sound_Client(const char * name,vrpn_Connection * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-888079"></a>

## vrpn_Sound_Client::~vrpn_Sound_Client

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 260 · prototype

```
vrpn_Sound_Client::~vrpn_Sound_Client()
```

Реализация для этой записи пока не установлена.

<a id="sym-888080"></a>

## vrpn_Sound_Client::playSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 264 · prototype

```
vrpn_int32 vrpn_Sound_Client::playSound(const vrpn_SoundID id,vrpn_int32 repeat)
```

Комментарий исходника

```
This command starts a sound playing, the repeat value indicates how
many times to play it.  Continuously if repeat is set to 0
```

<a id="sym-888081"></a>

## vrpn_Sound_Client::stopSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 265 · prototype

```
vrpn_int32 vrpn_Sound_Client::stopSound(const vrpn_SoundID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888082"></a>

## vrpn_Sound_Client::loadSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 268 · prototype

```
vrpn_SoundID vrpn_Sound_Client::loadSound(const char * sound,const vrpn_SoundID id,const vrpn_SoundDef soundDef)
```

Комментарий исходника

```
Loads a sound into memory on the server side, returns the ID value to be
used to refer to the sound from now on.  Pass in the path and filename
```

<a id="sym-888083"></a>

## vrpn_Sound_Client::unloadSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 270 · prototype

```
vrpn_int32 vrpn_Sound_Client::unloadSound(const vrpn_SoundID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-888084"></a>

## vrpn_Sound_Client::setSoundVolume

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 274 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundVolume(const vrpn_SoundID id,const vrpn_float64 volume)
```

Комментарий исходника

```
All the functions with change and sound in them, can change either an
already playing sound or one yet to be played
```

<a id="sym-888085"></a>

## vrpn_Sound_Client::setSoundPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 275 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundPose(const vrpn_SoundID id,vrpn_float64 position[3],vrpn_float64 orientation[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-888086"></a>

## vrpn_Sound_Client::setSoundVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 277 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundVelocity(const vrpn_SoundID id,const vrpn_float64 velocity[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-888087"></a>

## vrpn_Sound_Client::setSoundDistances

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 279 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundDistances(const vrpn_SoundID id,const vrpn_float64 max_front_dist,const vrpn_float64 min_front_dist,const vrpn_float64 max_back_dist,const vrpn_float64 min_back_dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-888088"></a>

## vrpn_Sound_Client::setSoundConeInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 284 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundConeInfo(const vrpn_SoundID id,const vrpn_float64 inner_angle,const vrpn_float64 outer_angle,const vrpn_float64 gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-888089"></a>

## vrpn_Sound_Client::setSoundDopScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 289 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundDopScale(const vrpn_SoundID id,vrpn_float64 dopfactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-888090"></a>

## vrpn_Sound_Client::setSoundEqValue

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 290 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundEqValue(const vrpn_SoundID id,vrpn_float64 eq_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-888091"></a>

## vrpn_Sound_Client::setSoundPitch

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 291 · prototype

```
vrpn_int32 vrpn_Sound_Client::setSoundPitch(const vrpn_SoundID id,vrpn_float64 pitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-888092"></a>

## vrpn_Sound_Client::setListenerPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 293 · prototype

```
vrpn_int32 vrpn_Sound_Client::setListenerPose(const vrpn_float64 position[3],const vrpn_float64 orientation[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-888093"></a>

## vrpn_Sound_Client::setListenerVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 295 · prototype

```
vrpn_int32 vrpn_Sound_Client::setListenerVelocity(const vrpn_float64 velocity[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-888094"></a>

## vrpn_Sound_Client::LoadModel_local

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 297 · prototype

```
vrpn_int32 vrpn_Sound_Client::LoadModel_local(const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-888095"></a>

## vrpn_Sound_Client::LoadModel_remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 300 · prototype

```
vrpn_int32 vrpn_Sound_Client::LoadModel_remote(const char * data)
```

Комментарий исходника

```
Remote stuff not supported yet!
```

<a id="sym-888096"></a>

## vrpn_Sound_Client::LoadPolyQuad

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 302 · prototype

```
vrpn_int32 vrpn_Sound_Client::LoadPolyQuad(const vrpn_QuadDef quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-888097"></a>

## vrpn_Sound_Client::LoadPolyTri

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 303 · prototype

```
vrpn_int32 vrpn_Sound_Client::LoadPolyTri(const vrpn_TriDef tri)
```

Реализация для этой записи пока не установлена.

<a id="sym-888098"></a>

## vrpn_Sound_Client::LoadMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 304 · prototype

```
vrpn_int32 vrpn_Sound_Client::LoadMaterial(const vrpn_int32 id,const vrpn_MaterialDef material)
```

Реализация для этой записи пока не установлена.

<a id="sym-888099"></a>

## vrpn_Sound_Client::setMaterialName

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 307 · prototype

```
vrpn_int32 vrpn_Sound_Client::setMaterialName(const int id,const char * materialname)
```

Реализация для этой записи пока не установлена.

<a id="sym-888100"></a>

## vrpn_Sound_Client::setMaterialTransGain

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 308 · prototype

```
vrpn_int32 vrpn_Sound_Client::setMaterialTransGain(const int id,const vrpn_float64 transmittance_gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-888101"></a>

## vrpn_Sound_Client::setMaterialTransHF

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 310 · prototype

```
vrpn_int32 vrpn_Sound_Client::setMaterialTransHF(const int id,const vrpn_float64 transmittance_hf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888102"></a>

## vrpn_Sound_Client::setMaterialReflGain

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 312 · prototype

```
vrpn_int32 vrpn_Sound_Client::setMaterialReflGain(const int id,const vrpn_float64 reflectance_gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-888103"></a>

## vrpn_Sound_Client::setMaterialReflHF

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 314 · prototype

```
vrpn_int32 vrpn_Sound_Client::setMaterialReflHF(const int id,const vrpn_float64 reflectance_hf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888104"></a>

## vrpn_Sound_Client::setPolyOF

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 317 · prototype

```
vrpn_int32 vrpn_Sound_Client::setPolyOF(const int id,const vrpn_float64 OF)
```

Реализация для этой записи пока не установлена.

<a id="sym-888105"></a>

## vrpn_Sound_Client::setQuadVertices

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 318 · prototype

```
vrpn_int32 vrpn_Sound_Client::setQuadVertices(const int id,const vrpn_float64 vertices[4][3])
```

Реализация для этой записи пока не установлена.

<a id="sym-888106"></a>

## vrpn_Sound_Client::setPolyMaterialName

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 319 · prototype

```
vrpn_int32 vrpn_Sound_Client::setPolyMaterialName(const int id,const char * materialname)
```

Реализация для этой записи пока не установлена.

<a id="sym-888107"></a>

## vrpn_Sound_Client::setTriVertices

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 321 · prototype

```
vrpn_int32 vrpn_Sound_Client::setTriVertices(const int id,const vrpn_float64 vertices[3][3])
```

Реализация для этой записи пока не установлена.

<a id="sym-888108"></a>

## vrpn_Sound_Client::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 323 · prototype

```
void vrpn_Sound_Client::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-888109"></a>

## vrpn_Sound_Client::receiveTextMessage

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 325 · prototype

```
void vrpn_Sound_Client::receiveTextMessage(const char * message,vrpn_uint32 type,vrpn_uint32 level,struct timeval msg_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-888110"></a>

## vrpn_Sound_Client::handle_receiveTextMessage

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 331 · prototype

```
void VRPN_CALLBACK vrpn_Sound_Client::handle_receiveTextMessage(void * userdata,const vrpn_TEXTCB t)
```

Реализация для этой записи пока не установлена.

<a id="sym-888111"></a>

## vrpn_Sound_Server::vrpn_Sound_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 347 · prototype

```
vrpn_Sound_Server::vrpn_Sound_Server(const char * name,vrpn_Connection * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-888112"></a>

## vrpn_Sound_Server::~vrpn_Sound_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 348 · prototype

```
vrpn_Sound_Server::~vrpn_Sound_Server()
```

Реализация для этой записи пока не установлена.

<a id="sym-888113"></a>

## vrpn_Sound_Server::playSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 350 · prototype

```
void vrpn_Sound_Server::playSound(vrpn_SoundID id,vrpn_int32 repeat,vrpn_SoundDef soundDef)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888114"></a>

## vrpn_Sound_Server::loadSoundLocal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 352 · prototype

```
void vrpn_Sound_Server::loadSoundLocal(char * filename,vrpn_SoundID id,vrpn_SoundDef soundDef)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888115"></a>

## vrpn_Sound_Server::loadSoundRemote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 354 · prototype

```
void vrpn_Sound_Server::loadSoundRemote(char * file,vrpn_SoundID id,vrpn_SoundDef soundDef)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888116"></a>

## vrpn_Sound_Server::stopSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 356 · prototype

```
void vrpn_Sound_Server::stopSound(vrpn_SoundID id)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888117"></a>

## vrpn_Sound_Server::unloadSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 357 · prototype

```
void vrpn_Sound_Server::unloadSound(vrpn_SoundID id)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888118"></a>

## vrpn_Sound_Server::changeSoundStatus

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 358 · prototype

```
void vrpn_Sound_Server::changeSoundStatus(vrpn_SoundID id,vrpn_SoundDef soundDef)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888119"></a>

## vrpn_Sound_Server::setListenerPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 359 · prototype

```
void vrpn_Sound_Server::setListenerPose(vrpn_PoseDef pose)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888120"></a>

## vrpn_Sound_Server::setListenerVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 360 · prototype

```
void vrpn_Sound_Server::setListenerVelocity(vrpn_float64 * velocity)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888121"></a>

## vrpn_Sound_Server::setSoundPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 362 · prototype

```
void vrpn_Sound_Server::setSoundPose(vrpn_SoundID id,vrpn_PoseDef pose)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888122"></a>

## vrpn_Sound_Server::setSoundVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 363 · prototype

```
void vrpn_Sound_Server::setSoundVelocity(vrpn_SoundID id,vrpn_float64 * velocity)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888123"></a>

## vrpn_Sound_Server::setSoundDistInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 364 · prototype

```
void vrpn_Sound_Server::setSoundDistInfo(vrpn_SoundID id,vrpn_float64 * distinfo)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888124"></a>

## vrpn_Sound_Server::setSoundConeInfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 365 · prototype

```
void vrpn_Sound_Server::setSoundConeInfo(vrpn_SoundID id,vrpn_float64 * coneinfo)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888125"></a>

## vrpn_Sound_Server::setSoundDoplerFactor

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 367 · prototype

```
void vrpn_Sound_Server::setSoundDoplerFactor(vrpn_SoundID id,vrpn_float64 doplerfactor)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888126"></a>

## vrpn_Sound_Server::setSoundEqValue

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 369 · prototype

```
void vrpn_Sound_Server::setSoundEqValue(vrpn_SoundID id,vrpn_float64 eqvalue)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888127"></a>

## vrpn_Sound_Server::setSoundPitch

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 370 · prototype

```
void vrpn_Sound_Server::setSoundPitch(vrpn_SoundID id,vrpn_float64 pitch)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888128"></a>

## vrpn_Sound_Server::setSoundVolume

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 371 · prototype

```
void vrpn_Sound_Server::setSoundVolume(vrpn_SoundID id,vrpn_float64 volume)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888129"></a>

## vrpn_Sound_Server::loadModelLocal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 372 · prototype

```
void vrpn_Sound_Server::loadModelLocal(const char * filename)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888130"></a>

## vrpn_Sound_Server::loadModelRemote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 373 · prototype

```
void vrpn_Sound_Server::loadModelRemote()
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888131"></a>

## vrpn_Sound_Server::loadPolyQuad

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 374 · prototype

```
void vrpn_Sound_Server::loadPolyQuad(vrpn_QuadDef * quad)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888132"></a>

## vrpn_Sound_Server::loadPolyTri

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 375 · prototype

```
void vrpn_Sound_Server::loadPolyTri(vrpn_TriDef * tri)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888133"></a>

## vrpn_Sound_Server::loadMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 376 · prototype

```
void vrpn_Sound_Server::loadMaterial(vrpn_MaterialDef * material,vrpn_int32 id)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888134"></a>

## vrpn_Sound_Server::setPolyQuadVertices

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 377 · prototype

```
void vrpn_Sound_Server::setPolyQuadVertices(vrpn_float64 vertices[4][3],const vrpn_int32 id)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888135"></a>

## vrpn_Sound_Server::setPolyTriVertices

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 379 · prototype

```
void vrpn_Sound_Server::setPolyTriVertices(vrpn_float64 vertices[3][3],const vrpn_int32 id)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888136"></a>

## vrpn_Sound_Server::setPolyOF

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 381 · prototype

```
void vrpn_Sound_Server::setPolyOF(vrpn_float64 OF,vrpn_int32 tag)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888137"></a>

## vrpn_Sound_Server::setPolyMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 382 · prototype

```
void vrpn_Sound_Server::setPolyMaterial(const char * material,vrpn_int32 tag)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888138"></a>

## vrpn_Sound_Server::handle_loadSoundLocal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 387 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadSoundLocal(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888139"></a>

## vrpn_Sound_Server::handle_loadSoundRemote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 389 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadSoundRemote(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888140"></a>

## vrpn_Sound_Server::handle_unloadSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 391 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_unloadSound(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888141"></a>

## vrpn_Sound_Server::handle_playSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 393 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_playSound(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888142"></a>

## vrpn_Sound_Server::handle_stopSound

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 395 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_stopSound(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888143"></a>

## vrpn_Sound_Server::handle_changeSoundStatus

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 397 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_changeSoundStatus(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888144"></a>

## vrpn_Sound_Server::handle_setListenerPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 399 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setListenerPose(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888145"></a>

## vrpn_Sound_Server::handle_setListenerVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 401 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setListenerVelocity(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888146"></a>

## vrpn_Sound_Server::handle_setSoundPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 404 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundPose(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888147"></a>

## vrpn_Sound_Server::handle_setSoundVelocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 406 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundVelocity(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888148"></a>

## vrpn_Sound_Server::handle_setSoundDistanceinfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 408 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundDistanceinfo(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888149"></a>

## vrpn_Sound_Server::handle_setSoundConeinfo

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 410 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundConeinfo(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888150"></a>

## vrpn_Sound_Server::handle_setSoundDoplerfactor

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 413 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundDoplerfactor(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888151"></a>

## vrpn_Sound_Server::handle_setSoundEqvalue

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 415 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundEqvalue(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888152"></a>

## vrpn_Sound_Server::handle_setSoundPitch

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 417 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundPitch(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888153"></a>

## vrpn_Sound_Server::handle_setSoundVolume

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 419 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setSoundVolume(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888154"></a>

## vrpn_Sound_Server::handle_loadModelLocal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 422 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadModelLocal(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888155"></a>

## vrpn_Sound_Server::handle_loadModelRemote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 424 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadModelRemote(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888156"></a>

## vrpn_Sound_Server::handle_loadPolyquad

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 426 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadPolyquad(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888157"></a>

## vrpn_Sound_Server::handle_loadPolytri

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 428 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadPolytri(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888158"></a>

## vrpn_Sound_Server::handle_loadMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 430 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_loadMaterial(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888159"></a>

## vrpn_Sound_Server::handle_setPolyquadVertices

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 432 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setPolyquadVertices(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888160"></a>

## vrpn_Sound_Server::handle_setPolytriVertices

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 434 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setPolytriVertices(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888161"></a>

## vrpn_Sound_Server::handle_setPolyOpeningfactor

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 436 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setPolyOpeningfactor(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888162"></a>

## vrpn_Sound_Server::handle_setPolyMaterial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Sound.h, строка 438 · prototype

```
int VRPN_CALLBACK vrpn_Sound_Server::handle_setPolyMaterial(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888163"></a>

## vrpn_Text_Sender::vrpn_Text_Sender

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 41 · function

```
vrpn_Text_Sender::vrpn_Text_Sender(const char * name,vrpn_Connection * c=NULL)
```

AST · строки 41–45

```
42 Инициализирует — : vrpn_BaseClass(name, c)
44 Вызывает init()
```

<a id="sym-888164"></a>

## vrpn_Text_Sender::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 48 · function

```
void vrpn_Text_Sender::mainloop(void)
```

AST · строки 48–52

```
50 Вызывает server_mainloop()
51 Если (d_connection)
51   Вызывает d_connection->mainloop()
```

<a id="sym-888165"></a>

## vrpn_Text_Sender::send_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 55 · prototype

```
int vrpn_Text_Sender::send_message(const char * msg,vrpn_TEXT_SEVERITY type=vrpn_TEXT_NORMAL,vrpn_uint32 level=0,const struct timeval time=vrpn_TEXT_NOW)
```

Комментарий исходника

```
Send a text message.
```

<a id="sym-888166"></a>

## vrpn_Text_Sender::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 62 · function

```
int vrpn_Text_Sender::register_types(void)
```

AST · строки 62–62

```
62 Возвращает 0
```

<a id="sym-888167"></a>

## vrpn_Text_Receiver::vrpn_Text_Receiver

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 70 · prototype

```
vrpn_Text_Receiver::vrpn_Text_Receiver(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается vrpn_Text_Receiver(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888168"></a>

## vrpn_Text_Receiver::~vrpn_Text_Receiver

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 71 · prototype

```
vrpn_Text_Receiver::~vrpn_Text_Receiver(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888169"></a>

## vrpn_Text_Receiver::register_message_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 72 · function

```
int vrpn_Text_Receiver::register_message_handler(void * userdata,vrpn_TEXTHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-888170"></a>

## vrpn_Text_Receiver::unregister_message_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 78 · function

```
int vrpn_Text_Receiver::unregister_message_handler(void * userdata,vrpn_TEXTHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–82

```
81 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-888171"></a>

## vrpn_Text_Receiver::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 84 · function

```
void vrpn_Text_Receiver::mainloop(void)
```

AST · строки 84–90

```
86 Если (d_connection)
87   Вызывает d_connection->mainloop()
88 Операция — ;
89 Вызывает client_mainloop()
```

<a id="sym-888172"></a>

## vrpn_Text_Receiver::handle_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 94 · prototype

```
int VRPN_CALLBACK vrpn_Text_Receiver::handle_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888173"></a>

## vrpn_Text_Receiver::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Text.h, строка 98 · function

```
int vrpn_Text_Receiver::register_types(void)
```

AST · строки 98–98

```
98 Возвращает 0
```

<a id="sym-888174"></a>

## vrpn_Semaphore::vrpn_Semaphore

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 66 · prototype

```
vrpn_Semaphore::vrpn_Semaphore(int cNumResources=1)
```

Комментарий исходника

```
@brief constructor - mutex by default (0 is a sync primitive)
```

<a id="sym-888175"></a>

## vrpn_Semaphore::~vrpn_Semaphore

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 69 · prototype

```
vrpn_Semaphore::~vrpn_Semaphore()
```

Комментарий исходника

```
@brief destructor
```

<a id="sym-888176"></a>

## vrpn_Semaphore::reset

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 73 · prototype

```
bool vrpn_Semaphore::reset(int cNumResources=1)
```

Комментарий исходника

```
@brief routine to reset it (true on success, false on failure)
(may create new semaphore)
```

<a id="sym-888177"></a>

## vrpn_Semaphore::p

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 77 · prototype

```
int vrpn_Semaphore::p()
```

Комментарий исходника

```
@brief Blocking acquire of resource. ("down")
@return 1 when it has acquired the resource, -1 on fail
```

<a id="sym-888178"></a>

## vrpn_Semaphore::v

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 81 · prototype

```
int vrpn_Semaphore::v()
```

Комментарий исходника

```
@brief Release of resource. ("up")
@return 0 when it has released the resource, -1 on fail
```

<a id="sym-888179"></a>

## vrpn_Semaphore::condP

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 86 · prototype

```
int vrpn_Semaphore::condP()
```

Комментарий исходника

```
@brief Non-blocking attempt to acquire resource ("down")
@return 0 if it could not access the resource
and 1 if it could (-1 on fail)
```

<a id="sym-888180"></a>

## vrpn_Semaphore::numResources

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 89 · prototype

```
int vrpn_Semaphore::numResources()
```

Комментарий исходника

```
@brief read values
```

<a id="sym-888181"></a>

## vrpn_Semaphore::vrpn_Semaphore

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 93 · prototype

```
vrpn_Semaphore::vrpn_Semaphore(const vrpn_Semaphore &)
```

Комментарий исходника

```
@brief non-copyable
```

<a id="sym-888182"></a>

## vrpn_Semaphore::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 95 · prototype

```
vrpn_Semaphore & vrpn_Semaphore::operator =(const vrpn_Semaphore &)
```

Комментарий исходника

```
@brief non-assignable
```

<a id="sym-888183"></a>

## vrpn_Semaphore::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 98 · prototype

```
bool vrpn_Semaphore::init()
```

Комментарий исходника

```
@name common init and destroy routines
@{
```

<a id="sym-888184"></a>

## vrpn_Semaphore::destroy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 99 · prototype

```
bool vrpn_Semaphore::destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-888185"></a>

## vrpn_Semaphore::allocArena

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 108 · prototype

```
void vrpn_Semaphore::allocArena()
```

Реализация для этой записи пока не установлена.

<a id="sym-888186"></a>

## vrpn::SemaphoreGuard::SemaphoreGuard

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 132 · prototype

```
vrpn::SemaphoreGuard::SemaphoreGuard(vrpn_Semaphore & sem)
```

Комментарий исходника

```
@brief Constructor that locks (p) the semaphore
```

<a id="sym-888187"></a>

## vrpn::SemaphoreGuard::SemaphoreGuard

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 135 · prototype

```
vrpn::SemaphoreGuard::SemaphoreGuard(vrpn_Semaphore & sem,try_to_lock_t)
```

Комментарий исходника

```
@brief overload that only tries to lock (condP) - doesn't block.
```

<a id="sym-888188"></a>

## vrpn::SemaphoreGuard::~SemaphoreGuard

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 138 · prototype

```
vrpn::SemaphoreGuard::~SemaphoreGuard()
```

Комментарий исходника

```
@brief Destructor that unlocks if we've locked.
```

<a id="sym-888189"></a>

## vrpn::SemaphoreGuard::locked

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 141 · function

```
bool vrpn::SemaphoreGuard::locked() const
```

AST · строки 141–141

```
141 Возвращает locked_
```

<a id="sym-888190"></a>

## vrpn::SemaphoreGuard::lock

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 144 · prototype

```
void vrpn::SemaphoreGuard::lock()
```

Комментарий исходника

```
@brief Locks the semaphore, if we haven't locked it already.
```

<a id="sym-888191"></a>

## vrpn::SemaphoreGuard::try_to_lock

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 147 · prototype

```
bool vrpn::SemaphoreGuard::try_to_lock()
```

Комментарий исходника

```
@brief Tries to lock - returns true if we locked it.
```

<a id="sym-888192"></a>

## vrpn::SemaphoreGuard::unlock

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 150 · prototype

```
void vrpn::SemaphoreGuard::unlock()
```

Комментарий исходника

```
@brief Unlocks the resource, if we have locked it.
```

<a id="sym-888193"></a>

## vrpn::SemaphoreGuard::handleLockResult_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 153 · prototype

```
void vrpn::SemaphoreGuard::handleLockResult_(int result)
```

Реализация для этой записи пока не установлена.

<a id="sym-888194"></a>

## vrpn::SemaphoreGuard::SemaphoreGuard

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 155 · prototype

```
vrpn::SemaphoreGuard::SemaphoreGuard(SemaphoreGuard const &)
```

Комментарий исходника

```
@brief non-copyable
```

<a id="sym-888195"></a>

## vrpn::SemaphoreGuard::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 157 · prototype

```
SemaphoreGuard & vrpn::SemaphoreGuard::operator =(SemaphoreGuard const &)
```

Комментарий исходника

```
@brief non-assignable
```

<a id="sym-888196"></a>

## vrpn_Thread::vrpn_Thread

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 190 · prototype

```
vrpn_Thread::vrpn_Thread(vrpn_THREAD_FUNC pfThread,vrpn_ThreadData td)
```

Комментарий исходника

```
args are the routine to run in the thread
a ThreadData struct which will be passed into
the thread (it will be passed as a void *).
```

<a id="sym-888197"></a>

## vrpn_Thread::~vrpn_Thread

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 191 · prototype

```
vrpn_Thread::~vrpn_Thread()
```

Реализация для этой записи пока не установлена.

<a id="sym-888198"></a>

## vrpn_Thread::go

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 202 · prototype

```
bool vrpn_Thread::go()
```

Комментарий исходника

```
start/kill the thread (true on success, false on failure)
```

<a id="sym-888199"></a>

## vrpn_Thread::kill

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 203 · prototype

```
bool vrpn_Thread::kill()
```

Реализация для этой записи пока не установлена.

<a id="sym-888200"></a>

## vrpn_Thread::running

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 206 · prototype

```
bool vrpn_Thread::running()
```

Комментарий исходника

```
thread info: check if running, get proc id
```

<a id="sym-888201"></a>

## vrpn_Thread::pid

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 207 · prototype

```
thread_t vrpn_Thread::pid()
```

Реализация для этой записи пока не установлена.

<a id="sym-888202"></a>

## vrpn_Thread::available

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 211 · prototype

```
bool vrpn_Thread::available()
```

Комментарий исходника

```
run-time user function to test if threads are available
(same value as #ifdef THREADS_AVAILABLE)
```

<a id="sym-888203"></a>

## vrpn_Thread::number_of_processors

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 214 · prototype

```
unsigned vrpn_Thread::number_of_processors()
```

Комментарий исходника

```
Number of processors available on this machine.
```

<a id="sym-888204"></a>

## vrpn_Thread::userData

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 220 · prototype

```
void vrpn_Thread::userData(void * pvNewUserData)
```

Комментарий исходника

```
This can be used to change the ThreadData user data ptr
between calls to go (ie, when a thread object is used
many times with different args).  This will take
effect the next time go() is called.
```

<a id="sym-888205"></a>

## vrpn_Thread::userData

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 221 · prototype

```
void * vrpn_Thread::userData()
```

Реализация для этой записи пока не установлена.

<a id="sym-888206"></a>

## vrpn_Thread::threadFuncShell

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 229 · prototype

```
void vrpn_Thread::threadFuncShell(void * pvThread)
```

Комментарий исходника

```
utility func for calling the specified function.
```

<a id="sym-888207"></a>

## vrpn_Thread::threadFuncShellPosix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 233 · prototype

```
void * vrpn_Thread::threadFuncShellPosix(void * pvThread)
```

Комментарий исходника

```
Posix version of the utility function, makes the
function prototype match.
```

<a id="sym-888208"></a>

## vrpn_test_threads_and_semaphores

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Thread.h, строка 240 · prototype

```
bool vrpn_test_threads_and_semaphores(void)
```

Комментарий исходника

```
Returns true if they work and false if they do not.
```

<a id="sym-888209"></a>

## vrpn_Tracker::vrpn_Tracker

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 57 · prototype

```
vrpn_Tracker::vrpn_Tracker(const char * name,vrpn_Connection * c=NULL,const char * tracker_cfg_file_name=NULL)
```

Комментарий исходника

```
vrpn_Tracker.cfg, in the "local" directory, is the default config file
. You can specify a different config file in the constructor. When
you do this, you must also specify a vrpn_Connection. Pass in NULL
if you don't have one. This awkwardness is because C++ requires that
only the rightmost arguments can use the default values, and that the
order of arguments must match the base class :(
```

<a id="sym-888210"></a>

## vrpn_Tracker::~vrpn_Tracker

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 60 · prototype

```
vrpn_Tracker::~vrpn_Tracker(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888211"></a>

## vrpn_Tracker::read_config_file

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 62 · prototype

```
int vrpn_Tracker::read_config_file(FILE * config_file,const char * tracker_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-888212"></a>

## vrpn_Tracker::print_latest_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 63 · prototype

```
void vrpn_Tracker::print_latest_report(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888213"></a>

## vrpn_Tracker::register_server_handlers

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 66 · prototype

```
int vrpn_Tracker::register_server_handlers(void)
```

Комментарий исходника

```
a tracker server should call the following to register the
default xform and workspace request handlers
```

<a id="sym-888214"></a>

## vrpn_Tracker::get_local_t2r

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 67 · prototype

```
void vrpn_Tracker::get_local_t2r(vrpn_float64 * vec,vrpn_float64 * quat)
```

Реализация для этой записи пока не установлена.

<a id="sym-888215"></a>

## vrpn_Tracker::get_local_u2s

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 68 · prototype

```
void vrpn_Tracker::get_local_u2s(vrpn_int32 sensor,vrpn_float64 * vec,vrpn_float64 * quat)
```

Реализация для этой записи пока не установлена.

<a id="sym-888216"></a>

## vrpn_Tracker::handle_t2r_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 71 · prototype

```
int VRPN_CALLBACK vrpn_Tracker::handle_t2r_request(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888217"></a>

## vrpn_Tracker::handle_u2s_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 73 · prototype

```
int VRPN_CALLBACK vrpn_Tracker::handle_u2s_request(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888218"></a>

## vrpn_Tracker::handle_workspace_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 75 · prototype

```
int VRPN_CALLBACK vrpn_Tracker::handle_workspace_request(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888219"></a>

## vrpn_Tracker::ensure_enough_unit2sensors

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 121 · prototype

```
bool vrpn_Tracker::ensure_enough_unit2sensors(unsigned num)
```

Реализация для этой записи пока не установлена.

<a id="sym-888220"></a>

## vrpn_Tracker::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 131 · prototype

```
int vrpn_Tracker::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-888221"></a>

## vrpn_Tracker::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 132 · prototype

```
int vrpn_Tracker::encode_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888222"></a>

## vrpn_Tracker::encode_vel_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 134 · prototype

```
int vrpn_Tracker::encode_vel_to(char * buf)
```

Комментарий исходника

```
Not all trackers will call the velocity and acceleration packers
```

<a id="sym-888223"></a>

## vrpn_Tracker::encode_acc_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 135 · prototype

```
int vrpn_Tracker::encode_acc_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888224"></a>

## vrpn_Tracker::encode_tracker2room_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 136 · prototype

```
int vrpn_Tracker::encode_tracker2room_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888225"></a>

## vrpn_Tracker::encode_unit2sensor_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 137 · prototype

```
int vrpn_Tracker::encode_unit2sensor_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888226"></a>

## vrpn_Tracker::encode_workspace_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 138 · prototype

```
int vrpn_Tracker::encode_workspace_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-888227"></a>

## vrpn_Tracker_Serial::vrpn_Tracker_Serial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 146 · prototype

```
vrpn_Tracker_Serial::vrpn_Tracker_Serial(const char * name,vrpn_Connection * c,const char * port="/dev/ttyS1",long baud=38400)
```

Вхождение вызова · строки 146–147

```
146 В теле другой функции вызывается vrpn_Tracker_Serial(const char *name, vrpn_Connection *c, const char *port = "/dev/ttyS1", long baud = 38400). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888228"></a>

## vrpn_Tracker_Serial::~vrpn_Tracker_Serial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 148 · prototype

```
vrpn_Tracker_Serial::~vrpn_Tracker_Serial()
```

Реализация для этой записи пока не установлена.

<a id="sym-888229"></a>

## vrpn_Tracker_Serial::get_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 161 · prototype

```
int vrpn_Tracker_Serial::get_report(void)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888230"></a>

## vrpn_Tracker_Serial::send_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 164 · prototype

```
void vrpn_Tracker_Serial::send_report(void)
```

Комментарий исходника

```
Sends the report that was just read.
```

<a id="sym-888231"></a>

## vrpn_Tracker_Serial::reset

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 167 · prototype

```
void vrpn_Tracker_Serial::reset(void)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888232"></a>

## vrpn_Tracker_Serial::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 172 · prototype

```
void vrpn_Tracker_Serial::mainloop()
```

Комментарий исходника

```
Uses the get_report, send_report, and reset routines to implement a
server
```

<a id="sym-888233"></a>

## vrpn_Tracker_USB::vrpn_Tracker_USB

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 183 · prototype

```
vrpn_Tracker_USB::vrpn_Tracker_USB(const char * name,vrpn_Connection * c,vrpn_uint16 vendor,vrpn_uint16 product,long baud=115200)
```

Вхождение вызова · строки 183–184

```
183 В теле другой функции вызывается vrpn_Tracker_USB(const char *name, vrpn_Connection *c, vrpn_uint16 vendor, vrpn_uint16 product, long baud = 115200). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888234"></a>

## vrpn_Tracker_USB::~vrpn_Tracker_USB

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 185 · prototype

```
vrpn_Tracker_USB::~vrpn_Tracker_USB()
```

Реализация для этой записи пока не установлена.

<a id="sym-888235"></a>

## vrpn_Tracker_USB::get_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 200 · prototype

```
int vrpn_Tracker_USB::get_report(void)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888236"></a>

## vrpn_Tracker_USB::send_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 203 · prototype

```
void vrpn_Tracker_USB::send_report(void)
```

Комментарий исходника

```
Sends the report that was just read.
```

<a id="sym-888237"></a>

## vrpn_Tracker_USB::reset

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 206 · prototype

```
void vrpn_Tracker_USB::reset(void)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-888238"></a>

## vrpn_Tracker_USB::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 211 · prototype

```
void vrpn_Tracker_USB::mainloop()
```

Комментарий исходника

```
Uses the get_report, send_report, and reset routines to implement a
server
```

<a id="sym-888239"></a>

## vrpn_Tracker_NULL::vrpn_Tracker_NULL

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 227 · prototype

```
vrpn_Tracker_NULL::vrpn_Tracker_NULL(const char * name,vrpn_Connection * c,vrpn_int32 sensors=1,vrpn_float64 Hz=1.0)
```

Вхождение вызова · строки 227–228

```
227 В теле другой функции вызывается vrpn_Tracker_NULL(const char *name, vrpn_Connection *c, vrpn_int32 sensors = 1, vrpn_float64 Hz = 1.0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888240"></a>

## vrpn_Tracker_NULL::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 229 · prototype

```
void vrpn_Tracker_NULL::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-888241"></a>

## vrpn_Tracker_NULL::setRedundantTransmission

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 231 · prototype

```
void vrpn_Tracker_NULL::setRedundantTransmission(vrpn_RedundantTransmission *)
```

Реализация для этой записи пока не установлена.

<a id="sym-888242"></a>

## vrpn_Tracker_Spin::vrpn_Tracker_Spin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 249 · prototype

```
vrpn_Tracker_Spin::vrpn_Tracker_Spin(const char * name,vrpn_Connection * c,vrpn_int32 sensors=1,vrpn_float64 reportRateHz=1.0,vrpn_float64 axisX=0,vrpn_float64 axisY=0,vrpn_float64 axisZ=1,vrpn_float64 spinRateHz=0.5)
```

Вхождение вызова · строки 249–252

```
249 В теле другой функции вызывается vrpn_Tracker_Spin(const char *name, vrpn_Connection *c, vrpn_int32 sensors = 1, vrpn_float64 reportRateHz = 1.0, vrpn_float64 axisX = 0, vrpn_float64 axisY = 0, vrpn_float64 axisZ = 1, vrpn_float64 spinRateHz = 0.5). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888243"></a>

## vrpn_Tracker_Spin::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 253 · prototype

```
void vrpn_Tracker_Spin::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-888244"></a>

## vrpn_Tracker_Server::vrpn_Tracker_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 275 · prototype

```
vrpn_Tracker_Server::vrpn_Tracker_Server(const char * name,vrpn_Connection * c,vrpn_int32 sensors=1)
```

Вхождение вызова · строки 275–276

```
275 В теле другой функции вызывается vrpn_Tracker_Server(const char *name, vrpn_Connection *c, vrpn_int32 sensors = 1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-888245"></a>

## vrpn_Tracker_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 279 · prototype

```
void vrpn_Tracker_Server::mainloop()
```

Комментарий исходника

```
This function should be called each time through app mainloop.
```

<a id="sym-888246"></a>

## vrpn_Tracker_Server::report_pose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 283 · prototype

```
int vrpn_Tracker_Server::report_pose(const int sensor,const struct timeval t,const vrpn_float64 position[3],const vrpn_float64 quaternion[4],const vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY)
```

Комментарий исходника

```
These functions should be called to report changes in state, once per
sensor.
```

<a id="sym-888247"></a>

## vrpn_Tracker_Server::report_pose_velocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 287 · prototype

```
int vrpn_Tracker_Server::report_pose_velocity(const int sensor,const struct timeval t,const vrpn_float64 position[3],const vrpn_float64 quaternion[4],const vrpn_float64 interval,const vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY)
```

Реализация для этой записи пока не установлена.

<a id="sym-888248"></a>

## vrpn_Tracker_Server::report_pose_acceleration

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 292 · prototype

```
int vrpn_Tracker_Server::report_pose_acceleration(const int sensor,const struct timeval t,const vrpn_float64 position[3],const vrpn_float64 quaternion[4],const vrpn_float64 interval,const vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY)
```

Реализация для этой записи пока не установлена.

<a id="sym-888249"></a>

## vrpn_Tracker_Sensor_Callbacks::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 383 · function

```
void vrpn_Tracker_Sensor_Callbacks::operator =(const vrpn_Tracker_Sensor_Callbacks & from)
```

AST · строки 383–389

```
385 Записывает в d_change значение from.d_change
386 Записывает в d_velchange значение from.d_velchange
387 Записывает в d_accchange значение from.d_accchange
388 Записывает в d_unit2sensorchange значение from.d_unit2sensorchange
```

<a id="sym-888250"></a>

## vrpn_Tracker_Remote::vrpn_Tracker_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 404 · prototype

```
vrpn_Tracker_Remote::vrpn_Tracker_Remote(const char * name,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
The name of the tracker to connect to, including connection name,
for example "Ceiling_tracker@ceiling.cs.unc.edu". If you already
have the connection open, you can specify it as the second parameter.
This allows both servers and clients in the same thread, for example.
If it is not specified, then the connection will be looked up based
on the name passed in.
```

<a id="sym-888251"></a>

## vrpn_Tracker_Remote::~vrpn_Tracker_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 407 · prototype

```
vrpn_Tracker_Remote::~vrpn_Tracker_Remote(void)
```

Комментарий исходника

```
unregister all of the handlers registered with the connection
```

<a id="sym-888252"></a>

## vrpn_Tracker_Remote::request_t2r_xform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 410 · prototype

```
int vrpn_Tracker_Remote::request_t2r_xform(void)
```

Комментарий исходника

```
request room from tracker xforms
```

<a id="sym-888253"></a>

## vrpn_Tracker_Remote::request_u2s_xform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 412 · prototype

```
int vrpn_Tracker_Remote::request_u2s_xform(void)
```

Комментарий исходника

```
request all available sensor from unit xforms
```

<a id="sym-888254"></a>

## vrpn_Tracker_Remote::request_workspace

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 414 · prototype

```
int vrpn_Tracker_Remote::request_workspace(void)
```

Комментарий исходника

```
request workspace bounding box
```

<a id="sym-888255"></a>

## vrpn_Tracker_Remote::set_update_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 417 · prototype

```
int vrpn_Tracker_Remote::set_update_rate(vrpn_float64 samplesPerSecond)
```

Комментарий исходника

```
set rate of p/v/a updates from the tracker
```

<a id="sym-888256"></a>

## vrpn_Tracker_Remote::reset_origin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 421 · prototype

```
int vrpn_Tracker_Remote::reset_origin(void)
```

Комментарий исходника

```
reset origin to current tracker location (e.g. - to reinitialize
a PHANToM in its reset position)
```

<a id="sym-888257"></a>

## vrpn_Tracker_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 424 · prototype

```
void vrpn_Tracker_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-888258"></a>

## vrpn_Tracker_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 430 · prototype

```
int vrpn_Tracker_Remote::register_change_handler(void * userdata,vrpn_TRACKERCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Комментарий исходника

```
(un)Register a callback handler to handle a position change
```

<a id="sym-888259"></a>

## vrpn_Tracker_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 433 · prototype

```
int vrpn_Tracker_Remote::unregister_change_handler(void * userdata,vrpn_TRACKERCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Реализация для этой записи пока не установлена.

<a id="sym-888260"></a>

## vrpn_Tracker_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 438 · prototype

```
int vrpn_Tracker_Remote::register_change_handler(void * userdata,vrpn_TRACKERVELCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Комментарий исходника

```
(un)Register a callback handler to handle a velocity change
```

<a id="sym-888261"></a>

## vrpn_Tracker_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 441 · prototype

```
int vrpn_Tracker_Remote::unregister_change_handler(void * userdata,vrpn_TRACKERVELCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Реализация для этой записи пока не установлена.

<a id="sym-888262"></a>

## vrpn_Tracker_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 446 · prototype

```
int vrpn_Tracker_Remote::register_change_handler(void * userdata,vrpn_TRACKERACCCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Комментарий исходника

```
(un)Register a callback handler to handle an acceleration change
```

<a id="sym-888263"></a>

## vrpn_Tracker_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 449 · prototype

```
int vrpn_Tracker_Remote::unregister_change_handler(void * userdata,vrpn_TRACKERACCCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Реализация для этой записи пока не установлена.

<a id="sym-888264"></a>

## vrpn_Tracker_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 455 · prototype

```
int vrpn_Tracker_Remote::register_change_handler(void * userdata,vrpn_TRACKERUNIT2SENSORCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Реализация для этой записи пока не установлена.

<a id="sym-888265"></a>

## vrpn_Tracker_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 459 · prototype

```
int vrpn_Tracker_Remote::unregister_change_handler(void * userdata,vrpn_TRACKERUNIT2SENSORCHANGEHANDLER handler,vrpn_int32 sensor=vrpn_ALL_SENSORS)
```

Реализация для этой записи пока не установлена.

<a id="sym-888266"></a>

## vrpn_Tracker_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 466 · function

```
int vrpn_Tracker_Remote::register_change_handler(void * userdata,vrpn_TRACKERWORKSPACECHANGEHANDLER handler)
```

Возвращает результат d_workspacechange_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–470

```
469 Возвращает d_workspacechange_list.register_handler(userdata, handler)
```

<a id="sym-888267"></a>

## vrpn_Tracker_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 472 · function

```
int vrpn_Tracker_Remote::unregister_change_handler(void * userdata,vrpn_TRACKERWORKSPACECHANGEHANDLER handler)
```

Возвращает результат d_workspacechange_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–476

```
475 Возвращает d_workspacechange_list.unregister_handler(userdata, handler)
```

<a id="sym-888268"></a>

## vrpn_Tracker_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 480 · function

```
int vrpn_Tracker_Remote::register_change_handler(void * userdata,vrpn_TRACKERTRACKER2ROOMCHANGEHANDLER handler)
```

Возвращает результат d_tracker2roomchange_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–484

```
483 Возвращает d_tracker2roomchange_list.register_handler(userdata, handler)
```

<a id="sym-888269"></a>

## vrpn_Tracker_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 486 · function

```
int vrpn_Tracker_Remote::unregister_change_handler(void * userdata,vrpn_TRACKERTRACKER2ROOMCHANGEHANDLER handler)
```

Возвращает результат d_tracker2roomchange_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–490

```
489 Возвращает d_tracker2roomchange_list.unregister_handler(userdata, handler)
```

<a id="sym-888270"></a>

## vrpn_Tracker_Remote::ensure_enough_sensor_callbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 497 · prototype

```
bool vrpn_Tracker_Remote::ensure_enough_sensor_callbacks(unsigned num)
```

Реализация для этой записи пока не установлена.

<a id="sym-888271"></a>

## vrpn_Tracker_Remote::handle_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 504 · prototype

```
int VRPN_CALLBACK vrpn_Tracker_Remote::handle_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888272"></a>

## vrpn_Tracker_Remote::handle_vel_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 506 · prototype

```
int VRPN_CALLBACK vrpn_Tracker_Remote::handle_vel_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888273"></a>

## vrpn_Tracker_Remote::handle_acc_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 508 · prototype

```
int VRPN_CALLBACK vrpn_Tracker_Remote::handle_acc_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888274"></a>

## vrpn_Tracker_Remote::handle_tracker2room_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 510 · prototype

```
int VRPN_CALLBACK vrpn_Tracker_Remote::handle_tracker2room_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888275"></a>

## vrpn_Tracker_Remote::handle_unit2sensor_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 512 · prototype

```
int VRPN_CALLBACK vrpn_Tracker_Remote::handle_unit2sensor_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888276"></a>

## vrpn_Tracker_Remote::handle_workspace_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Tracker.h, строка 514 · prototype

```
int VRPN_CALLBACK vrpn_Tracker_Remote::handle_workspace_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-888277"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXR.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkXR)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-888278"></a>

## FLiveLinkXRModule::StartupModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXR.cpp, строка 9 · function

```
void FLiveLinkXRModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-888279"></a>

## FLiveLinkXRModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXR.cpp, строка 13 · function

```
void FLiveLinkXRModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-888280"></a>

## FLiveLinkXRSource::FLiveLinkXRSource

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 24 · function

```
FLiveLinkXRSource::FLiveLinkXRSource(const FLiveLinkXRConnectionSettings & InConnectionSettings)
```

AST · строки 24–57

```
25 Инициализирует — : ConnectionSettings(InConnectionSettings)
27 Записывает в SourceStatus значение LOCTEXT("SourceStatus_NoData", "No data")
28 Записывает в SourceType значение LOCTEXT("SourceType_XR", "XR")
29 Записывает в SourceMachineName значение LOCTEXT("XRSourceMachineName", "Local XR")
31 Если (!GEngine->XRSystem.IsValid())
33   Вызывает UE_LOGF(LogLiveLinkXR, Error, "LiveLinkXRSource: Couldn't find a valid XR System")
34   Завершает вызов без значения
37 Если (GEngine->XRSystem->GetSystemName() != FName(TEXT("OpenXR")))
39   Вызывает UE_LOG(LogLiveLinkXR, Error, TEXT("LiveLinkXRSource: Couldn't find a compatible XR System - LiveLinkXR is only compatible with OpenXR"))
40   Завершает вызов без значения
43 Если (!FLiveLinkXROpenXRExtModule::IsAvailable())
45   Вызывает UE_LOGF(LogLiveLinkXR, Error, "LiveLinkXRSource: FLiveLinkXROpenXRExtModule not available")
46   Завершает вызов без значения
49 Объявляет — TSharedPtr<FLiveLinkXROpenXRExtension> XrExt = FLiveLinkXROpenXRExtModule::Get().GetExtension();
50 Если (!ensure(XrExt) || !XrExt->IsSupported())
52   Вызывает UE_LOGF(LogLiveLinkXR, Error, "LiveLinkXRSource: Extension plugin failed to initialize")
53   Завершает вызов без значения
56 Записывает в DeferredStartDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveLinkXRSource::Start)
```

<a id="sym-888281"></a>

## FLiveLinkXRSource::~FLiveLinkXRSource

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 59 · function

```
FLiveLinkXRSource::~FLiveLinkXRSource()
```

AST · строки 59–80

```
62 Если (DeferredStartDelegateHandle.IsValid())
64   Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
67 Если (Client)
69   Вызывает Client->OnLiveLinkSubjectAdded().Remove(OnSubjectAddedDelegate)
72 Вызывает Stop()
74 Если (Thread != nullptr)
76   Вызывает Thread->WaitForCompletion()
77   Операция — delete Thread
78   Записывает в Thread значение nullptr
```

<a id="sym-888282"></a>

## FLiveLinkXRSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 82 · function

```
void FLiveLinkXRSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 82–88

```
84 Записывает в Client значение InClient
85 Записывает в SourceGuid значение InSourceGuid
87 Записывает в OnSubjectAddedDelegate значение Client->OnLiveLinkSubjectAdded().AddRaw(this, &FLiveLinkXRSource::OnLiveLinkSubjectAdded)
```

<a id="sym-888283"></a>

## FLiveLinkXRSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 90 · function

```
void FLiveLinkXRSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 90–99

```
92 Записывает в SavedSourceSettings значение Cast<ULiveLinkXRSourceSettings>(Settings)
93 Если (!ensure(SavedSourceSettings))
95   Завершает вызов без значения
98 Записывает в LocalUpdateRateInHz значение SavedSourceSettings->LocalUpdateRateInHz
```

<a id="sym-888284"></a>

## FLiveLinkXRSource::Update

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 101 · function

```
void FLiveLinkXRSource::Update()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-888285"></a>

## FLiveLinkXRSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 105 · function

```
bool FLiveLinkXRSource::IsSourceStillValid() const
```

AST · строки 105–110

```
108 Объявляет — const bool bIsSourceValid = !bStopping && (Thread != nullptr);
109 Возвращает bIsSourceValid
```

<a id="sym-888286"></a>

## FLiveLinkXRSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 112 · function

```
bool FLiveLinkXRSource::RequestSourceShutdown()
```

AST · строки 112–117

```
114 Вызывает Stop()
116 Возвращает true
```

<a id="sym-888287"></a>

## FLiveLinkXRSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 119 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkXRSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkXRSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает ULiveLinkXRSourceSettings::StaticClass()
```

<a id="sym-888288"></a>

## FLiveLinkXRSource::Start

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 125 · function

```
void FLiveLinkXRSource::Start()
```

AST · строки 125–139

```
127 Вызывает check(DeferredStartDelegateHandle.IsValid())
129 Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
130 Вызывает DeferredStartDelegateHandle.Reset()
132 Записывает в SourceStatus значение LOCTEXT("SourceStatus_Receiving", "Receiving")
134 Объявляет — static std::atomic<int32> ReceiverIndex = 0;
135 Записывает в ThreadName значение "LiveLinkXR Receiver "
136 Вызывает ThreadName.AppendInt(++ReceiverIndex)
138 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-888289"></a>

## FLiveLinkXRSource::Stop

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 141 · function

```
void FLiveLinkXRSource::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в bStopping значение true
```

<a id="sym-888290"></a>

## FLiveLinkXRSource::Run

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 146 · function

```
uint32 FLiveLinkXRSource::Run()
```

AST · строки 146–199

```
148 Объявляет — TWeakPtr<FLiveLinkXROpenXRExtension> WeakExt;
149 Если (ensure(FLiveLinkXROpenXRExtModule::IsAvailable()))
151   Записывает в WeakExt значение FLiveLinkXROpenXRExtModule::Get().GetExtension()
152   Вызывает ensure(WeakExt.IsValid())
155 Объявляет — TMap<FName, FTransform> SubjectPoses;
156 Объявляет — double LastFrameTimeSec = -DBL_MAX;
157 Цикл с условием — while (!bStopping)
160   Объявляет — const double FrameIntervalSec = 1.0 / LocalUpdateRateInHz;
161   Объявляет — const double TimeNowSec = FApp::GetCurrentTime();
162   Если (TimeNowSec >= (LastFrameTimeSec + FrameIntervalSec))
164     Записывает в LastFrameTimeSec значение TimeNowSec
167     Вызывает SubjectPoses.Reset()
169     Если (TSharedPtr<FLiveLinkXROpenXRExtension> XrExt = WeakExt.Pin())
171       Вызывает XrExt->GetSubjectPoses(SubjectPoses)
173     Иначе
175       Вызывает UE_LOGF(LogLiveLinkXR, Error, "Source thread couldn't pin FLiveLinkXROpenXRExtension; stopping")
176       Записывает в bStopping значение true
177       Возвращает 1
180     Перебор — for (const TPair<FName, FTransform>& SubjectPose : SubjectPoses)
182       Объявляет — const FName& SubjectName = SubjectPose.Key;
184       Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkTransformFrameData::StaticStruct());
185       Объявляет — FLiveLinkTransformFrameData* TransformFrameData = FrameData.Cast<FLiveLinkTransformFrameData>();
186       Записывает в TransformFrameData->Transform значение SubjectPose.Value
189       Вызывает TransformFrameData->MetaData.StringMetaData.Add(FName(TEXT("DeviceControlId")), SubjectName.ToString())
191       Вызывает Send(&FrameData, SubjectName)
195   Вызывает FPlatformProcess::Sleep(0.001f)
198 Возвращает 0
```

<a id="sym-888291"></a>

## FLiveLinkXRSource::Send

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 201 · function

```
void FLiveLinkXRSource::Send(FLiveLinkFrameDataStruct * FrameDataToSend,FName SubjectName)
```

AST · строки 201–223

```
203 Если (bStopping || (Client == nullptr))
205   Завершает вызов без значения
208 Если (!EncounteredSubjects.Contains(SubjectName))
212   Если (!Client->GetSubjects(true, true).Contains(FLiveLinkSubjectKey(SourceGuid, SubjectName)))
214     Вызывает SubjectsToRebroadcast.Add(SubjectName)
217   Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkTransformStaticData::StaticStruct());
218   Вызывает Client->PushSubjectStaticData_AnyThread({SourceGuid, SubjectName}, ULiveLinkTransformRole::StaticClass(), MoveTemp(StaticData))
219   Вызывает EncounteredSubjects.Add(SubjectName)
222 Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, SubjectName }, MoveTemp(*FrameDataToSend))
```

<a id="sym-888292"></a>

## FLiveLinkXRSource::OnLiveLinkSubjectAdded

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 225 · function

```
void FLiveLinkXRSource::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 225–236

```
228 Если (SubjectsToRebroadcast.Contains(InSubjectKey.SubjectName))
230   Объявляет — ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(Client->GetSubjectSettings(InSubjectKey));
231   Если (SubjectSettings)
233     Записывает в SubjectSettings->bRebroadcastSubject значение true
```

<a id="sym-888293"></a>

## FLiveLinkXRSource::GetDeviceTypeName

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSource.cpp, строка 238 · function

```
const FString FLiveLinkXRSource::GetDeviceTypeName(EXRTrackedDeviceType DeviceType)
```

AST · строки 238–249

```
240 Выбор ветви — switch ((int32)DeviceType)
242   Ветка (int32)EXRTrackedDeviceType::Invalid
242     Возвращает TEXT("Invalid")
243   Ветка (int32)EXRTrackedDeviceType::HeadMountedDisplay
243     Возвращает TEXT("HMD")
244   Ветка (int32)EXRTrackedDeviceType::Controller
244     Возвращает TEXT("Controller")
245   Ветка (int32)EXRTrackedDeviceType::Other
245     Возвращает TEXT("Tracker")
248 Возвращает FString::Printf(TEXT("Unknown (%i)"), (int32)DeviceType)
```

<a id="sym-888294"></a>

## ULiveLinkXRSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSourceFactory.cpp, строка 10 · function

```
FText ULiveLinkXRSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "LiveLinkXR Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("SourceDisplayName", "LiveLinkXR Source")
```

<a id="sym-888295"></a>

## ULiveLinkXRSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSourceFactory.cpp, строка 15 · function

```
FText ULiveLinkXRSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Allows creation of multiple LiveLink sources using the XR tracking system". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("SourceTooltip", "Allows creation of multiple LiveLink sources using the XR tracking system")
```

<a id="sym-888296"></a>

## ULiveLinkXRSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSourceFactory.cpp, строка 20 · function

```
TSharedPtr<SWidget> ULiveLinkXRSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 20–24

```
22 Возвращает SNew(SLiveLinkXRSourceFactory) .OnConnectionSettingsAccepted(FOnLiveLinkXRConnectionSettingsAccepted::CreateUObject(this, &ULiveLinkXRSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated))
```

<a id="sym-888297"></a>

## ULiveLinkXRSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSourceFactory.cpp, строка 26 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkXRSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 26–34

```
28 Объявляет — FLiveLinkXRConnectionSettings ConnectionSettings;
29 Если (!ConnectionString.IsEmpty())
31   Вызывает FLiveLinkXRConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("ULiveLinkXRSourceFactory"))
33 Возвращает MakeShared<FLiveLinkXRSource>(ConnectionSettings)
```

<a id="sym-888298"></a>

## ULiveLinkXRSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/LiveLinkXRSourceFactory.cpp, строка 36 · function

```
void ULiveLinkXRSourceFactory::CreateSourceFromSettings(FLiveLinkXRConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 36–43

```
38 Объявляет — FString ConnectionString;
39 Вызывает FLiveLinkXRConnectionSettings::StaticStruct()->ExportText(ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
41 Объявляет — TSharedPtr<FLiveLinkXRSource> SharedPtr = MakeShared<FLiveLinkXRSource>(InConnectionSettings);
42 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-888299"></a>

## SLiveLinkXRSourceFactory::Construct

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/SLiveLinkXRSourceFactory.cpp, строка 17 · function

```
void SLiveLinkXRSourceFactory::Construct(const FArguments & Args)
```

AST · строки 17–51

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
22   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
23   Объявляет — FDetailsViewArgs DetailArgs;
24   Записывает в DetailArgs.bAllowSearch значение false
25   Записывает в DetailArgs.bShowScrollBar значение false
27   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
29   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FLiveLinkXRConnectionSettings::StaticStruct())
30   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
31   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
33   Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SLiveLinkXRSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-888300"></a>

## SLiveLinkXRSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/SLiveLinkXRSourceFactory.cpp, строка 53 · function

```
FReply SLiveLinkXRSourceFactory::OnSettingsAccepted()
```

AST · строки 53–61

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
57   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
60 Возвращает FReply::Handled()
```

<a id="sym-888301"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/SLiveLinkXRSourceFactory.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkXRConnectionSettingsAccepted,FLiveLinkXRConnectionSettings)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkXRConnectionSettingsAccepted,FLiveLinkXRConnectionSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-888302"></a>

## SLiveLinkXRSourceFactory::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/SLiveLinkXRSourceFactory.h, строка 21 · function

```
SLiveLinkXRSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkXRSourceFactory)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-888303"></a>

## SLiveLinkXRSourceFactory::SLATE_EVENT

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/SLiveLinkXRSourceFactory.h, строка 23 · prototype

```
SLiveLinkXRSourceFactory::SLATE_EVENT(FOnLiveLinkXRConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-888304"></a>

## SLiveLinkXRSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Private/SLiveLinkXRSourceFactory.h, строка 37 · prototype

```
FReply SLiveLinkXRSourceFactory::OnSettingsAccepted()
```

[Разбор связанной реализации](symbols-0889.md#sym-888300)

<a id="sym-888305"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXR.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkXR,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-888306"></a>

## FLiveLinkXRModule::Get

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXR.h, строка 14 · function

```
FLiveLinkXRModule & FLiveLinkXRModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::Get().LoadModuleChecked<FLiveLinkXRModule>(TEXT("LiveLinkXR"))
```

<a id="sym-888307"></a>

## FLiveLinkXRModule::StartupModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXR.h, строка 20 · prototype

```
void FLiveLinkXRModule::StartupModule()
```

[Разбор связанной реализации](symbols-0889.md#sym-888278)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-888308"></a>

## FLiveLinkXRModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXR.h, строка 21 · prototype

```
void FLiveLinkXRModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0889.md#sym-888279)

<a id="sym-888309"></a>

## FLiveLinkXRSource::FLiveLinkXRSource

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 23 · prototype

```
FLiveLinkXRSource::FLiveLinkXRSource(const FLiveLinkXRConnectionSettings & InConnectionSettings)
```

[Разбор связанной реализации](symbols-0889.md#sym-888280)

<a id="sym-888310"></a>

## FLiveLinkXRSource::~FLiveLinkXRSource

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 25 · prototype

```
FLiveLinkXRSource::~FLiveLinkXRSource()
```

[Разбор связанной реализации](symbols-0889.md#sym-888281)

<a id="sym-888311"></a>

## FLiveLinkXRSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 29 · prototype

```
void FLiveLinkXRSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0889.md#sym-888282)

<a id="sym-888312"></a>

## FLiveLinkXRSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 30 · prototype

```
void FLiveLinkXRSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0889.md#sym-888283)

<a id="sym-888313"></a>

## FLiveLinkXRSource::Update

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 31 · prototype

```
void FLiveLinkXRSource::Update()
```

[Разбор связанной реализации](symbols-0889.md#sym-888284)

<a id="sym-888314"></a>

## FLiveLinkXRSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 33 · prototype

```
bool FLiveLinkXRSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888285)

<a id="sym-888315"></a>

## FLiveLinkXRSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 35 · prototype

```
bool FLiveLinkXRSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0889.md#sym-888286)

<a id="sym-888316"></a>

## FLiveLinkXRSource::GetSourceType

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 37 · function

```
FText FLiveLinkXRSource::GetSourceType() const
```

AST · строки 37–37

```
37 Возвращает SourceType
```

<a id="sym-888317"></a>

## FLiveLinkXRSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 38 · function

```
FText FLiveLinkXRSource::GetSourceMachineName() const
```

AST · строки 38–38

```
38 Возвращает SourceMachineName
```

<a id="sym-888318"></a>

## FLiveLinkXRSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 39 · function

```
FText FLiveLinkXRSource::GetSourceStatus() const
```

AST · строки 39–39

```
39 Возвращает SourceStatus
```

<a id="sym-888319"></a>

## FLiveLinkXRSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 41 · prototype

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkXRSource::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888287)

<a id="sym-888320"></a>

## FLiveLinkXRSource::Init

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 47 · function

```
bool FLiveLinkXRSource::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-888321"></a>

## FLiveLinkXRSource::Run

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 48 · prototype

```
uint32 FLiveLinkXRSource::Run()
```

[Разбор связанной реализации](symbols-0889.md#sym-888290)

<a id="sym-888322"></a>

## FLiveLinkXRSource::Start

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 49 · prototype

```
void FLiveLinkXRSource::Start()
```

[Разбор связанной реализации](symbols-0889.md#sym-888288)

<a id="sym-888323"></a>

## FLiveLinkXRSource::Stop

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 50 · prototype

```
void FLiveLinkXRSource::Stop()
```

[Разбор связанной реализации](symbols-0889.md#sym-888289)

<a id="sym-888324"></a>

## FLiveLinkXRSource::Exit

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 51 · function

```
void FLiveLinkXRSource::Exit()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-888325"></a>

## FLiveLinkXRSource::Send

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 55 · prototype

```
void FLiveLinkXRSource::Send(FLiveLinkFrameDataStruct * FrameDataToSend,FName SubjectName)
```

[Разбор связанной реализации](symbols-0889.md#sym-888291)

<a id="sym-888326"></a>

## FLiveLinkXRSource::GetDeviceTypeName

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 58 · prototype

```
const FString FLiveLinkXRSource::GetDeviceTypeName(EXRTrackedDeviceType DeviceType)
```

[Разбор связанной реализации](symbols-0889.md#sym-888293)

<a id="sym-888327"></a>

## FLiveLinkXRSource::OnLiveLinkSubjectAdded

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSource.h, строка 62 · prototype

```
void FLiveLinkXRSource::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey InSubjectKey)
```

[Разбор связанной реализации](symbols-0889.md#sym-888292)

Комментарий исходника

```
Callback when the a livelink subject has been added
```

<a id="sym-888328"></a>

## ULiveLinkXRSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSourceFactory.h, строка 15 · prototype

```
FText ULiveLinkXRSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888294)

<a id="sym-888329"></a>

## ULiveLinkXRSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSourceFactory.h, строка 16 · prototype

```
FText ULiveLinkXRSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888295)

<a id="sym-888330"></a>

## ULiveLinkXRSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSourceFactory.h, строка 18 · function

```
EMenuType ULiveLinkXRSourceFactory::GetMenuType() const
```

AST · строки 18–18

```
18 Возвращает EMenuType::SubPanel
```

<a id="sym-888331"></a>

## ULiveLinkXRSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSourceFactory.h, строка 19 · prototype

```
TSharedPtr<SWidget> ULiveLinkXRSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888296)

<a id="sym-888332"></a>

## ULiveLinkXRSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSourceFactory.h, строка 20 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkXRSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888297)

<a id="sym-888333"></a>

## ULiveLinkXRSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/Public/LiveLinkXRSourceFactory.h, строка 23 · prototype

```
void ULiveLinkXRSourceFactory::CreateSourceFromSettings(FLiveLinkXRConnectionSettings ConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888298)

<a id="sym-888334"></a>

## FLiveLinkXROpenXRExtension::FLiveLinkXROpenXRExtension

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 22 · prototype

```
FLiveLinkXROpenXRExtension::FLiveLinkXROpenXRExtension()
```

[Разбор связанной реализации](symbols-0889.md#sym-888354)

<a id="sym-888335"></a>

## FLiveLinkXROpenXRExtension::~FLiveLinkXROpenXRExtension

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 23 · prototype

```
FLiveLinkXROpenXRExtension::~FLiveLinkXROpenXRExtension()
```

[Разбор связанной реализации](symbols-0889.md#sym-888355)

<a id="sym-888336"></a>

## FLiveLinkXROpenXRExtension::IsSupported

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 25 · function

```
bool FLiveLinkXROpenXRExtension::IsSupported() const
```

AST · строки 25–25

```
25 Возвращает bIsSupported
```

<a id="sym-888337"></a>

## FLiveLinkXROpenXRExtension::GetSubjectPoses

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 26 · prototype

```
void FLiveLinkXROpenXRExtension::GetSubjectPoses(TMap<FName,FTransform> & OutPoseMap)
```

[Разбор связанной реализации](symbols-0889.md#sym-888356)

<a id="sym-888338"></a>

## FLiveLinkXROpenXRExtension::GetDisplayName

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 29 · function

```
FString FLiveLinkXROpenXRExtension::GetDisplayName()
```

AST · строки 29–32

```
31 Возвращает FString(TEXT("LiveLinkXR"))
```

<a id="sym-888339"></a>

## FLiveLinkXROpenXRExtension::GetOptionalExtensions

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 34 · prototype

```
bool FLiveLinkXROpenXRExtension::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0889.md#sym-888357)

<a id="sym-888340"></a>

## FLiveLinkXROpenXRExtension::PostCreateInstance

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 35 · prototype

```
void FLiveLinkXROpenXRExtension::PostCreateInstance(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0889.md#sym-888358)

<a id="sym-888341"></a>

## FLiveLinkXROpenXRExtension::PostCreateSession

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 36 · prototype

```
void FLiveLinkXROpenXRExtension::PostCreateSession(XrSession InSession)
```

[Разбор связанной реализации](symbols-0889.md#sym-888359)

<a id="sym-888342"></a>

## FLiveLinkXROpenXRExtension::OnDestroySession

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 37 · prototype

```
void FLiveLinkXROpenXRExtension::OnDestroySession(XrSession InSession)
```

[Разбор связанной реализации](symbols-0889.md#sym-888360)

<a id="sym-888343"></a>

## FLiveLinkXROpenXRExtension::GetReferenceSpace

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 41 · prototype

```
XrSpace FLiveLinkXROpenXRExtension::GetReferenceSpace() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888361)

<a id="sym-888344"></a>

## FLiveLinkXROpenXRExtension::GetXrTimeNow

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 42 · prototype

```
XrResult FLiveLinkXROpenXRExtension::GetXrTimeNow(XrTime & OutXrTime) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888362)

<a id="sym-888345"></a>

## FLiveLinkXROpenXRExtension::LocateSpace

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExt.h, строка 44 · prototype

```
bool FLiveLinkXROpenXRExtension::LocateSpace(XrSpace InSpace,XrSpace InRefSpace,XrTime InTime,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0889.md#sym-888363)

<a id="sym-888346"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExtModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkXROpenXRExt,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-888347"></a>

## FLiveLinkXROpenXRExtModule::Get

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExtModule.h, строка 24 · function

```
FLiveLinkXROpenXRExtModule & FLiveLinkXROpenXRExtModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<FLiveLinkXROpenXRExtModule>("LiveLinkXROpenXRExt")
```

<a id="sym-888348"></a>

## FLiveLinkXROpenXRExtModule::IsAvailable

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExtModule.h, строка 34 · function

```
bool FLiveLinkXROpenXRExtModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("LiveLinkXROpenXRExt")
```

<a id="sym-888349"></a>

## FLiveLinkXROpenXRExtModule::GetExtension

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExtModule.h, строка 39 · prototype

```
TSharedPtr<FLiveLinkXROpenXRExtension> FLiveLinkXROpenXRExtModule::GetExtension()
```

[Разбор связанной реализации](symbols-0889.md#sym-888368)

<a id="sym-888350"></a>

## FLiveLinkXROpenXRExtModule::StartupModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExtModule.h, строка 42 · prototype

```
void FLiveLinkXROpenXRExtModule::StartupModule()
```

[Разбор связанной реализации](symbols-0889.md#sym-888366)

<a id="sym-888351"></a>

## FLiveLinkXROpenXRExtModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Internal/LiveLinkXROpenXRExtModule.h, строка 43 · prototype

```
void FLiveLinkXROpenXRExtModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0889.md#sym-888367)

<a id="sym-888352"></a>

## GetPath

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 21 · function

```
XrPath GetPath(XrInstance Instance,const char * PathString)
```

AST · строки 21–27

```
23 Объявляет — XrPath Path = XR_NULL_PATH;
24 Объявляет — XrResult Result = xrStringToPath(Instance, PathString, &Path);
25 Вызывает check(XR_SUCCEEDED(Result))
26 Возвращает Path
```

<a id="sym-888353"></a>

## GetPath

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 29 · function

```
XrPath GetPath(XrInstance Instance,const FString & PathString)
```

AST · строки 29–32

```
31 Возвращает GetPath(Instance, StringCast<ANSICHAR>(*PathString).Get())
```

<a id="sym-888354"></a>

## FLiveLinkXROpenXRExtension::FLiveLinkXROpenXRExtension

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 36 · function

```
FLiveLinkXROpenXRExtension::FLiveLinkXROpenXRExtension()
```

Передаёт управление RegisterOpenXRExtensionModularFeature без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает RegisterOpenXRExtensionModularFeature()
```

<a id="sym-888355"></a>

## FLiveLinkXROpenXRExtension::~FLiveLinkXROpenXRExtension

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 42 · function

```
FLiveLinkXROpenXRExtension::~FLiveLinkXROpenXRExtension()
```

Передаёт управление UnregisterOpenXRExtensionModularFeature без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает UnregisterOpenXRExtensionModularFeature()
```

<a id="sym-888356"></a>

## FLiveLinkXROpenXRExtension::GetSubjectPoses

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 48 · function

```
void FLiveLinkXROpenXRExtension::GetSubjectPoses(TMap<FName,FTransform> & OutPoseMap)
```

AST · строки 48–82

```
50 Объявляет — XrTime PoseTime;
51 Если (!XR_ENSURE(GetXrTimeNow(PoseTime)))
53   Завершает вызов без значения
56 Объявляет — XrSpace RefSpace = GetReferenceSpace();
57 Если (RefSpace == XR_NULL_HANDLE)
59   Завершает вызов без значения
62 Объявляет — TArray<int32> Devices;
64 Если (GEngine && GEngine->XRSystem.IsValid())
66   Объявляет — IXRTrackingSystem* XRTrackingSystem = GEngine->XRSystem.Get();
67   Объявляет — IOpenXRHMD* OpenXRHMD = XRTrackingSystem->GetIOpenXRHMD();
69   Если (XRTrackingSystem->EnumerateTrackedDevices(Devices))
71     Перебор — for (int32 DeviceId : Devices)
73       Объявляет — FName Path;
74       Объявляет — FTransform Location;
75       Если (LocateSpace(OpenXRHMD->GetTrackedDeviceSpace(DeviceId), RefSpace, PoseTime, Location))
77         Вызывает OutPoseMap.Emplace(FOpenXRPath(OpenXRHMD->GetTrackedDevicePath(DeviceId)), Location)
```

<a id="sym-888357"></a>

## FLiveLinkXROpenXRExtension::GetOptionalExtensions

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 85 · function

```
bool FLiveLinkXROpenXRExtension::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 85–92

```
87 Ветка препроцессора — #if PLATFORM_WINDOWS
88   Вызывает OutExtensions.Add(XR_KHR_WIN32_CONVERT_PERFORMANCE_COUNTER_TIME_EXTENSION_NAME)
91 Возвращает true
```

<a id="sym-888358"></a>

## FLiveLinkXROpenXRExtension::PostCreateInstance

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 95 · function

```
void FLiveLinkXROpenXRExtension::PostCreateInstance(XrInstance InInstance)
```

AST · строки 95–126

```
97 Записывает в Instance значение InInstance
99 Записывает в bIsSupported значение false
101 Если (!IOpenXRHMDModule::IsAvailable())
103   Вызывает UE_LOGF(LogLiveLinkXROpenXRExt, Error, "IOpenXRHMDModule not available")
104   Завершает вызов без значения
107 Ветка препроцессора — #if PLATFORM_WINDOWS
108   Если (!IOpenXRHMDModule::Get().IsExtensionEnabled("XR_KHR_win32_convert_performance_counter_time"))
110     Вызывает UE_LOGF(LogLiveLinkXROpenXRExt, Error, "XR_KHR_win32_convert_performance_counter_time extension not available")
111     Завершает вызов без значения
114   Если (!XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrConvertWin32PerformanceCounterToTimeKHR", reinterpret_cast<PFN_xrVoidFunction*>(&PfnXrConvertWin32PerformanceCounterToTimeKHR))))
117     Вызывает UE_LOG(LogLiveLinkXROpenXRExt, Error, TEXT("Couldn't resolve xrConvertWin32PerformanceCounterToTimeKHR"))
118     Завершает вызов без значения
121   Записывает в bIsSupported значение true
122   Ветка препроцессора — #else
123     Вызывает UE_LOGF(LogLiveLinkXROpenXRExt, Error, "Support not implemented for this platform")
124     Завершает вызов без значения
```

<a id="sym-888359"></a>

## FLiveLinkXROpenXRExtension::PostCreateSession

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 129 · function

```
void FLiveLinkXROpenXRExtension::PostCreateSession(XrSession InSession)
```

AST · строки 129–165

```
132 Объявляет — static FName SystemName(TEXT("OpenXR"));
133 Если (ensure(GEngine->XRSystem.IsValid()) && ensure(GEngine->XRSystem->GetSystemName() == SystemName))
135   Записывает в WorldToMetersScale значение GEngine->XRSystem.Get()->GetWorldToMetersScale()
139 Объявляет — uint32_t ReferenceSpacesCount;
140 Вызывает XR_ENSURE(xrEnumerateReferenceSpaces(InSession, 0, &ReferenceSpacesCount, nullptr))
142 Объявляет — TArray<XrReferenceSpaceType> Spaces;
143 Вызывает Spaces.SetNum(ReferenceSpacesCount)
144 Перебор — for (XrReferenceSpaceType& SpaceIter : Spaces)
147   Записывает в SpaceIter значение XR_REFERENCE_SPACE_TYPE_VIEW
149 Вызывает XR_ENSURE(xrEnumerateReferenceSpaces(InSession, (uint32_t)Spaces.Num(), &ReferenceSpacesCount, Spaces.GetData()))
150 Вызывает ensure(ReferenceSpacesCount == Spaces.Num())
152 Объявляет — XrReferenceSpaceCreateInfo SpaceInfo{ XR_TYPE_REFERENCE_SPACE_CREATE_INFO, nullptr };
153 Записывает в SpaceInfo.poseInReferenceSpace значение ToXrPose(FTransform::Identity)
155 Вызывает ensure(Spaces.Contains(XR_REFERENCE_SPACE_TYPE_LOCAL))
156 Записывает в SpaceInfo.referenceSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL
157 Вызывает XR_ENSURE(xrCreateReferenceSpace(InSession, &SpaceInfo, &LocalSpace))
159 Если (Spaces.Contains(XR_REFERENCE_SPACE_TYPE_STAGE))
161   Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_STAGE
162   Записывает в SpaceInfo.referenceSpaceType значение TrackingSpaceType
163   Вызывает XR_ENSURE(xrCreateReferenceSpace(InSession, &SpaceInfo, &StageSpace))
```

<a id="sym-888360"></a>

## FLiveLinkXROpenXRExtension::OnDestroySession

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 168 · function

```
void FLiveLinkXROpenXRExtension::OnDestroySession(XrSession InSession)
```

AST · строки 168–181

```
170 Если (LocalSpace != XR_NULL_HANDLE)
172   Вызывает XR_ENSURE(xrDestroySpace(LocalSpace))
173   Записывает в LocalSpace значение XR_NULL_HANDLE
176 Если (StageSpace != XR_NULL_HANDLE)
178   Вызывает XR_ENSURE(xrDestroySpace(StageSpace))
179   Записывает в StageSpace значение XR_NULL_HANDLE
```

<a id="sym-888361"></a>

## FLiveLinkXROpenXRExtension::GetReferenceSpace

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 184 · function

```
XrSpace FLiveLinkXROpenXRExtension::GetReferenceSpace() const
```

AST · строки 184–192

```
186 Выбор ветви — switch (TrackingSpaceType)
188   Ветка XR_REFERENCE_SPACE_TYPE_STAGE
188     Возвращает StageSpace
189   Ветка XR_REFERENCE_SPACE_TYPE_LOCAL
189     Возвращает LocalSpace
190   Ветка default
190     Вызывает checkNoEntry()
190     Возвращает XR_NULL_HANDLE
```

<a id="sym-888362"></a>

## FLiveLinkXROpenXRExtension::GetXrTimeNow

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 195 · function

```
XrResult FLiveLinkXROpenXRExtension::GetXrTimeNow(XrTime & OutXrTime) const
```

AST · строки 195–208

```
197 Ветка препроцессора — #if PLATFORM_WINDOWS
198   Если (ensure(Instance) && ensure(PfnXrConvertWin32PerformanceCounterToTimeKHR))
200     Объявляет — Windows::LARGE_INTEGER CyclesNow;
201     Вызывает Windows::QueryPerformanceCounter(&CyclesNow)
203     Возвращает PfnXrConvertWin32PerformanceCounterToTimeKHR(Instance, &CyclesNow, &OutXrTime)
207 Возвращает XR_ERROR_FEATURE_UNSUPPORTED
```

<a id="sym-888363"></a>

## FLiveLinkXROpenXRExtension::LocateSpace

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExt.cpp, строка 210 · function

```
bool FLiveLinkXROpenXRExtension::LocateSpace(XrSpace InSpace,XrSpace InRefSpace,XrTime InTime,FTransform & OutTransform)
```

AST · строки 210–233

```
212 Объявляет — XrSpaceLocation XrLocation{ XR_TYPE_SPACE_LOCATION, nullptr };
213 Если (XR_SUCCEEDED(xrLocateSpace(InSpace, InRefSpace, InTime, &XrLocation)))
215   Если ((XrLocation.locationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT) == 0 || (XrLocation.locationFlags & XR_SPACE_LOCATION_POSITION_TRACKED_BIT) == 0)
218     Возвращает false
221   Если ((XrLocation.locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) == 0 || (XrLocation.locationFlags & XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT) == 0)
224     Возвращает false
227   Записывает в OutTransform значение FTransform( ToFQuat(XrLocation.pose.orientation), ToFVector(XrLocation.pose.position, WorldToMetersScale) )
230   Возвращает true
232 Возвращает false
```

<a id="sym-888364"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExtModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkXROpenXRExt)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-888365"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExtModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FLiveLinkXROpenXRExtModule,LiveLinkXROpenXRExt)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-888366"></a>

## FLiveLinkXROpenXRExtModule::StartupModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExtModule.cpp, строка 13 · function

```
void FLiveLinkXROpenXRExtModule::StartupModule()
```

AST · строки 13–16

```
15 Записывает в OpenXrExt значение MakeShared<FLiveLinkXROpenXRExtension>()
```

<a id="sym-888367"></a>

## FLiveLinkXROpenXRExtModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExtModule.cpp, строка 19 · function

```
void FLiveLinkXROpenXRExtModule::ShutdownModule()
```

Передаёт управление OpenXrExt.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает OpenXrExt.Reset()
```

<a id="sym-888368"></a>

## FLiveLinkXROpenXRExtModule::GetExtension

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/Private/LiveLinkXROpenXRExtModule.cpp, строка 25 · function

```
TSharedPtr<FLiveLinkXROpenXRExtension> FLiveLinkXROpenXRExtModule::GetExtension()
```

AST · строки 25–28

```
27 Возвращает OpenXrExt
```

<a id="sym-888369"></a>

## STakeRecordDetailsRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 32 · function

```
STakeRecordDetailsRow::SLATE_BEGIN_ARGS(STakeRecordDetailsRow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-888370"></a>

## STakeRecordDetailsRow::Construct

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 37 · function

```
void STakeRecordDetailsRow::Construct(const FArguments & InArgs,TWeakPtr<IConcertSyncClient> InSyncClient,TWeakPtr<IConcertClientSession> InClientSession,TSharedPtr<FConcertClientRecordSetting> InClientInfo,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 37–47

```
41 Записывает в SyncClient значение MoveTemp(InSyncClient)
42 Записывает в ClientSession значение MoveTemp(InClientSession)
43 Записывает в ClientRecordSetting значение MoveTemp(InClientInfo)
44 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertClientRecordSetting>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
46 Вызывает SetToolTipText(MakeAttributeSP(this, &STakeRecordDetailsRow::GetRowToolTip))
```

<a id="sym-888371"></a>

## STakeRecordDetailsRow::GenerateWidgetForColumn

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 50 · function

```
TSharedRef<SWidget> STakeRecordDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 50–110

```
52 Операция — using ThisType = STakeRecordDetailsRow;
53 Если (ColumnName == TakeRecordDetailsUI::DisplayNameColumnName)
55   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Font(this, &STakeRecordDetailsRow::GetAvatarFont) .ColorAndOpacity(this, &STakeRecordDetailsRow::GetAvatarColor) .Text(FEditorFontGlyphs::Square) ] // The client display name. +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(FLinearColor(0.75f, 0.75f, 0.75f)) .Padding(FMargin(6.0f, 4.0f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(GetDisplayName()) ] ]
82 Иначе
82   Если (ColumnName == TakeRecordDetailsUI::RecordOnClientColumnName)
84     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SAssignNew(RecordOnClient,SCheckBox) .IsChecked(this, &ThisType::GetRecordOnClientState) .OnCheckStateChanged(this, &ThisType::SetRecordOnClientState) .IsEnabled(this, &ThisType::CheckBoxEnabled) .ToolTipText_Lambda([this](){return GetRecordOnClientToolTip();}) ]
95   Иначе
97     Вызывает check(ColumnName == TakeRecordDetailsUI::TransactSourcesColumnName)
99     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SAssignNew(TransactSources,SCheckBox) .IsChecked(this, &ThisType::GetTransactSourceState) .OnCheckStateChanged(this, &ThisType::SetTransactSourceState) .IsEnabled(this, &ThisType::CheckBoxEnabled) .ToolTipText_Lambda([this](){return GetTransactSourceToolTip();}) ]
```

<a id="sym-888372"></a>

## STakeRecordDetailsRow::GenerateWidgetForColumn::__anon1504e93c0102

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 92 · function

```
STakeRecordDetailsRow::GenerateWidgetForColumn::__anon1504e93c0102()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает GetRecordOnClientToolTip()
```

<a id="sym-888373"></a>

## STakeRecordDetailsRow::GenerateWidgetForColumn::__anon1504e93c0202

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 107 · function

```
STakeRecordDetailsRow::GenerateWidgetForColumn::__anon1504e93c0202()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Возвращает GetTransactSourceToolTip()
```

<a id="sym-888374"></a>

## STakeRecordDetailsRow::GetToolTipNoSync

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 112 · function

```
FText STakeRecordDetailsRow::GetToolTipNoSync()
```

AST · строки 112–115

```
114 Возвращает FText::Format(LOCTEXT("NoSyncEnabled_ToolTip", "Synchronize Take Recorder Transactions Disabled on {0}"), GetDisplayName())
```

<a id="sym-888375"></a>

## STakeRecordDetailsRow::GetRecordOnClientToolTip

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 117 · function

```
FText STakeRecordDetailsRow::GetRecordOnClientToolTip()
```

AST · строки 117–128

```
119 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
120 Если (RecordSettingPin.IsValid())
122   Если (RecordSettingPin->bTakeSyncEnabled)
124     Возвращает LOCTEXT("RecordOnClient_ToolTip", "Sets whether this client should receive take record events.")
127 Возвращает GetToolTipNoSync()
```

<a id="sym-888376"></a>

## STakeRecordDetailsRow::GetTransactSourceToolTip

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 130 · function

```
FText STakeRecordDetailsRow::GetTransactSourceToolTip()
```

AST · строки 130–141

```
132 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
133 Если (RecordSettingPin.IsValid())
135   Если (RecordSettingPin->bTakeSyncEnabled)
137     Возвращает LOCTEXT("TransactSources_ToolTip", "Sets whether this client should transmit any take sources to clients.")
140 Возвращает GetToolTipNoSync()
```

<a id="sym-888377"></a>

## STakeRecordDetailsRow::GetRecordOnClientState

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 143 · function

```
ECheckBoxState STakeRecordDetailsRow::GetRecordOnClientState() const
```

AST · строки 143–154

```
145 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
146 Если (RecordSettingPin.IsValid())
148   Если (RecordSettingPin->Settings.bRecordOnClient)
150     Возвращает ECheckBoxState::Checked
153 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-888378"></a>

## STakeRecordDetailsRow::GetTransactSourceState

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 155 · function

```
ECheckBoxState STakeRecordDetailsRow::GetTransactSourceState() const
```

AST · строки 155–166

```
157 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
158 Если (RecordSettingPin.IsValid())
160   Если (RecordSettingPin->Settings.bTransactSources)
162     Возвращает ECheckBoxState::Checked
165 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-888379"></a>

## STakeRecordDetailsRow::SetRecordOnClientState

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 168 · function

```
void STakeRecordDetailsRow::SetRecordOnClientState(ECheckBoxState InValue)
```

AST · строки 168–176

```
170 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
171 Если (RecordSettingPin.IsValid())
173   Записывает в RecordSettingPin->Settings.bRecordOnClient значение ECheckBoxState::Checked == InValue?true:false
174   Вызывает NotifyChange(RecordSettingPin)
```

<a id="sym-888380"></a>

## STakeRecordDetailsRow::SetTransactSourceState

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 178 · function

```
void STakeRecordDetailsRow::SetTransactSourceState(ECheckBoxState InValue)
```

AST · строки 178–186

```
180 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
181 Если (RecordSettingPin.IsValid())
183   Записывает в RecordSettingPin->Settings.bTransactSources значение ECheckBoxState::Checked == InValue?true:false
184   Вызывает NotifyChange(RecordSettingPin)
```

<a id="sym-888381"></a>

## STakeRecordDetailsRow::CheckBoxEnabled

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 188 · function

```
bool STakeRecordDetailsRow::CheckBoxEnabled() const
```

AST · строки 188–196

```
190 Объявляет — TSharedPtr<FConcertClientRecordSetting> Setting = ClientRecordSetting.Pin();
191 Если (Setting.IsValid())
193   Возвращает Setting->bTakeSyncEnabled
195 Возвращает false
```

<a id="sym-888382"></a>

## STakeRecordDetailsRow::UpdateUI

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 198 · function

```
void STakeRecordDetailsRow::UpdateUI()
```

AST · строки 198–216

```
200 Объявляет — TSharedPtr<FConcertClientRecordSetting> Setting = ClientRecordSetting.Pin();
201 Если (Setting.IsValid())
203   Если (RecordOnClient.IsValid())
205     Вызывает RecordOnClient->SetEnabled(Setting->bTakeSyncEnabled)
206     Вызывает RecordOnClient->SetIsChecked(Setting->Settings.bRecordOnClient)
207     Вызывает RecordOnClient->SetToolTipText(GetRecordOnClientToolTip())
209   Если (TransactSources.IsValid())
211     Вызывает TransactSources->SetEnabled(Setting->bTakeSyncEnabled)
212     Вызывает TransactSources->SetIsChecked(Setting->Settings.bTransactSources)
213     Вызывает TransactSources->SetToolTipText(GetTransactSourceToolTip())
```

<a id="sym-888383"></a>

## STakeRecordDetailsRow::GetRowToolTip

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 218 · function

```
FText STakeRecordDetailsRow::GetRowToolTip() const
```

AST · строки 218–224

```
222 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
223 Возвращает RecordSettingPin.IsValid() ? RecordSettingPin->Details.ToDisplayString() : FText()
```

<a id="sym-888384"></a>

## STakeRecordDetailsRow::GetDisplayName

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 226 · function

```
FText STakeRecordDetailsRow::GetDisplayName() const
```

AST · строки 226–246

```
228 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
229 Если (RecordSettingPin.IsValid())
234   Объявляет — TSharedPtr<IConcertClientSession> ClientSessionPin = ClientSession.Pin();
235   Если (ClientSessionPin.IsValid() && RecordSettingPin->Details.ClientEndpointId == ClientSessionPin->GetSessionClientEndpointId())
237     Возвращает FText::Format(LOCTEXT("ClientDisplayNameIsYouFmt", "{0} (You)"), FText::FromString(ClientSessionPin->GetLocalClientInfo().DisplayName))
242   Возвращает FText::FromString(RecordSettingPin->Details.ClientInfo.DisplayName)
245 Возвращает FText()
```

<a id="sym-888385"></a>

## STakeRecordDetailsRow::GetAvatarFont

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 248 · function

```
FSlateFontInfo STakeRecordDetailsRow::GetAvatarFont() const
```

AST · строки 248–270

```
250 Объявляет — static const FName ButtonIconSyle = TEXT("FontAwesome.10");
252 Объявляет — FSlateFontInfo ClientIconFontInfo = FAppStyle::Get().GetFontStyle(ButtonIconSyle);
253 Записывает в ClientIconFontInfo.Size значение 8
254 Записывает в ClientIconFontInfo.OutlineSettings.OutlineSize значение 1
256 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
257 Если (RecordSettingPin.IsValid())
259   Объявляет — FConcertSessionClientInfo& Client = RecordSettingPin->Details;
260   Объявляет — FLinearColor ClientOutlineColor = Client.ClientInfo.AvatarColor * 0.6f;
261   Записывает в ClientOutlineColor.A значение Client.ClientInfo.AvatarColor.A
262   Записывает в ClientIconFontInfo.OutlineSettings.OutlineColor значение ClientOutlineColor
264 Иначе
266   Записывает в ClientIconFontInfo.OutlineSettings.OutlineColor значение FLinearColor(0.75, 0.75, 0.75)
269 Возвращает ClientIconFontInfo
```

<a id="sym-888386"></a>

## STakeRecordDetailsRow::GetAvatarColor

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 272 · function

```
FSlateColor STakeRecordDetailsRow::GetAvatarColor() const
```

AST · строки 272–281

```
274 Объявляет — TSharedPtr<FConcertClientRecordSetting> RecordSettingPin = ClientRecordSetting.Pin();
275 Если (RecordSettingPin.IsValid())
277   Возвращает RecordSettingPin->Details.ClientInfo.AvatarColor
280 Возвращает FSlateColor(FLinearColor(0.75, 0.75, 0.75))
```

<a id="sym-888387"></a>

## STakeRecordDetailsRow::NotifyChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 283 · function

```
void STakeRecordDetailsRow::NotifyChange(TSharedPtr<FConcertClientRecordSetting> & RecordSettingPin)
```

AST · строки 283–288

```
285 Вызывает check(RecordSettingPin.IsValid())
286 Объявляет — const FConcertClientRecordSetting& Ref = *RecordSettingPin.Get();
287 Вызывает SettingChangeDelegate.Broadcast(Ref)
```

<a id="sym-888388"></a>

## STakeRecordDetailsRow::SettingChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 290 · function

```
FOnConcertRecordSettingChanged & STakeRecordDetailsRow::SettingChanged()
```

Границы Ctags · строки 290–293

```
292 Возвращает SettingChangeDelegate
```

<a id="sym-888389"></a>

## GetLocalSessionConcertClientAsRecordSetting

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 307 · function

```
FConcertClientRecordSetting GetLocalSessionConcertClientAsRecordSetting(UConcertSessionRecordSettings const * RecordSettings,TSharedPtr<IConcertClientSession> & Session)
```

AST · строки 307–320

```
311 Объявляет — UConcertTakeSynchronization const* TakeSync = GetDefault<UConcertTakeSynchronization>();
312 Объявляет — const FConcertClientInfo &ClientInfo = Session->GetLocalClientInfo();
313 Объявляет — FConcertClientRecordSetting LocalClientRecordSetting;
314 Записывает в LocalClientRecordSetting.Details.ClientEndpointId значение Session->GetSessionClientEndpointId()
316 Записывает в LocalClientRecordSetting.Details.ClientInfo значение ClientInfo
317 Записывает в LocalClientRecordSetting.Settings значение RecordSettings->LocalSettings
318 Записывает в LocalClientRecordSetting.bTakeSyncEnabled значение TakeSync->bSyncTakeRecordingTransactions
319 Возвращает MoveTemp(LocalClientRecordSetting)
```

<a id="sym-888390"></a>

## FConcertTakeRecorderClientSessionCustomization::PopulateClientList

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 322 · function

```
void FConcertTakeRecorderClientSessionCustomization::PopulateClientList()
```

AST · строки 322–349

```
324 Вызывает Clients.Reset()
325 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
326 Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
327 Объявляет — TSharedPtr<IConcertClientSession> Session = ConcertClient->GetCurrentSession();
329 Если (Session)
331   Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
333   Вызывает Clients.Reserve(RecordSettings->RemoteSettings.Num()+1)
335   Объявляет — FConcertClientRecordSetting Local = GetLocalSessionConcertClientAsRecordSetting(RecordSettings,Session);
337   Вызывает Clients.Emplace(MakeShared<FConcertClientRecordSetting>(MoveTemp(Local)))
338   Перебор — for (FConcertClientRecordSetting const& Client : RecordSettings->RemoteSettings)
340     Вызывает Clients.Emplace(MakeShared<FConcertClientRecordSetting>(Client))
344 Если (ClientsListViewWeak.IsValid())
346   Объявляет — TSharedPtr<SListViewClientRecordSetting> ClientsListView = ClientsListViewWeak.Pin();
347   Вызывает ClientsListView->RequestListRefresh()
```

<a id="sym-888391"></a>

## FConcertTakeRecorderClientSessionCustomization::FindClientSettings

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 351 · function

```
const FConcertClientRecordSetting * FConcertTakeRecorderClientSessionCustomization::FindClientSettings(const FGuid & EndpointSettings) const
```

AST · строки 351–355

```
353 Объявляет — const int32 Index = InternalFindClientSettingsIndex(EndpointSettings);
354 Возвращает Clients.IsValidIndex(Index) ? Clients[Index].Get() : nullptr
```

<a id="sym-888392"></a>

## FConcertTakeRecorderClientSessionCustomization::UpdateClientSettings

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 357 · function

```
void FConcertTakeRecorderClientSessionCustomization::UpdateClientSettings(EConcertClientStatus Status,const FConcertClientRecordSetting & RecordSetting)
```

AST · строки 357–395

```
359 Объявляет — const int32 Index = InternalFindClientSettingsIndex(RecordSetting.Details.ClientEndpointId);
361 Выбор ветви — switch (Status)
363   Ветка EConcertClientStatus::Connected
364     Вызывает Clients.Emplace(MakeShared<FConcertClientRecordSetting>(RecordSetting))
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EConcertClientStatus::Updated
367     Вызывает check(Index != INDEX_NONE)
368     Записывает в Clients[Index]->Settings значение RecordSetting.Settings
369     Записывает в Clients[Index]->bTakeSyncEnabled значение RecordSetting.bTakeSyncEnabled
370     Выходит из ближайшего цикла или switch — break;
371   Ветка EConcertClientStatus::Disconnected
372     Вызывает check(Index != INDEX_NONE)
373     Вызывает Clients.RemoveAt(Index)
374     Выходит из ближайшего цикла или switch — break;
375   Ветка default
375     Вызывает checkNoEntry()
378 Если (ClientsListViewWeak.IsValid())
380   Объявляет — const TSharedPtr<SListViewClientRecordSetting> ClientsListView = ClientsListViewWeak.Pin();
381   Если (Status == EConcertClientStatus::Disconnected || Status == EConcertClientStatus::Connected )
384     Вызывает ClientsListView->RequestListRefresh()
386   Иначе
388     Объявляет — const TSharedPtr<STakeRecordDetailsRow> Row = StaticCastSharedPtr<STakeRecordDetailsRow>(ClientsListView->WidgetFromItem(Clients[Index]));
389     Если (Row.IsValid())
391       Вызывает Row->UpdateUI()
```

<a id="sym-888393"></a>

## FConcertTakeRecorderClientSessionCustomization::RecordSettingChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 397 · function

```
void FConcertTakeRecorderClientSessionCustomization::RecordSettingChange(const FConcertClientRecordSetting & RecordSetting)
```

Передаёт управление OnRecordSettingDelegate.Broadcast с аргументами RecordSetting. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает OnRecordSettingDelegate.Broadcast(RecordSetting)
```

<a id="sym-888394"></a>

## FConcertTakeRecorderClientSessionCustomization::InternalFindClientSettingsIndex

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 402 · function

```
int32 FConcertTakeRecorderClientSessionCustomization::InternalFindClientSettingsIndex(const FGuid & ClientEndpointId) const
```

AST · строки 402–408

```
404 Возвращает Clients.IndexOfByPredicate([&ClientEndpointId](const TSharedPtr<FConcertClientRecordSetting>& Setting) { return Setting->Details.ClientEndpointId == ClientEndpointId; })
```

<a id="sym-888395"></a>

## FConcertTakeRecorderClientSessionCustomization::InternalFindClientSettingsIndex::__anon1504e93c0302

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 405 · function

```
FConcertTakeRecorderClientSessionCustomization::InternalFindClientSettingsIndex::__anon1504e93c0302(const TSharedPtr<FConcertClientRecordSetting>& Setting)
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [&ClientEndpointId]
406 Возвращает Setting->Details.ClientEndpointId == ClientEndpointId
```

<a id="sym-888396"></a>

## FConcertTakeRecorderClientSessionCustomization::CustomizeDetails

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 410 · function

```
void FConcertTakeRecorderClientSessionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 410–455

```
412 Объявляет — IDetailCategoryBuilder& RecordSettings = DetailLayout.EditCategory(TEXT("Multi-user Client Record Settings"));
414 Объявляет — TSharedPtr<IPropertyHandle> SettingsProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertSessionRecordSettings, LocalSettings));
416 Вызывает SettingsProperty->MarkHiddenByCustomization()
419 Объявляет — TSharedPtr<IPropertyHandle> RemoteSettingsProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertSessionRecordSettings, RemoteSettings));
421 Вызывает RemoteSettingsProperty->MarkHiddenByCustomization()
423 Вызывает PopulateClientList()
424 Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Customization Event")
426 Объявляет — FDetailWidgetRow& Row = RecordSettings.AddCustomRow(LOCTEXT("MultiUserRecordSettings", "Multi-user Client Record Settings"));
427 Объявляет — auto HandleGenerateRow = [this](TSharedPtr<FConcertClientRecordSetting> InClientInfo, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient(); TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession(); TSharedRef<STakeRecordDetailsRow> Row = SNew(STakeRecordDetailsRow, ConcertSyncClient, ConcertClientSession, InClientInfo, OwnerTable); Row->SettingChanged().AddSP(this,&FConcertTakeRecorderClientSessionCustomization::RecordSettingChange); return Row; };
437 Операция — Row.WholeRowContent() [ SAssignNew(ClientsListViewWeak,SListView<TSharedPtr<FConcertClientRecordSetting>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&Clients) .OnGenerateRow_Lambda(HandleGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(TakeRecordDetailsUI::DisplayNameColumnName) .DefaultLabel(LOCTEXT("UserDisplayName", "Display Name")) +SHeaderRow::Column(TakeRecordDetailsUI::RecordOnClientColumnName) .DefaultLabel(LOCTEXT("RecordOnClient", "Record On Client")) +SHeaderRow::Column(TakeRecordDetailsUI::TransactSourcesColumnName) .DefaultLabel(LOCTEXT("TransactSources", "Transact Sources")) ) ]
```

<a id="sym-888397"></a>

## FConcertTakeRecorderClientSessionCustomization::CustomizeDetails::__anon1504e93c0402

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.cpp, строка 429 · function

```
TSharedRef<ITableRow> FConcertTakeRecorderClientSessionCustomization::CustomizeDetails::__anon1504e93c0402(TSharedPtr<FConcertClientRecordSetting> InClientInfo, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 429–436

```
427 Захват лямбды — [this]
430 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
431 Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
432 Объявляет — TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession();
433 Объявляет — TSharedRef<STakeRecordDetailsRow> Row = SNew(STakeRecordDetailsRow, ConcertSyncClient, ConcertClientSession, InClientInfo, OwnerTable);
434 Вызывает Row->SettingChanged().AddSP(this,&FConcertTakeRecorderClientSessionCustomization::RecordSettingChange)
435 Возвращает Row
```

<a id="sym-888398"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertRecordSettingChanged,const FConcertClientRecordSetting &)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertRecordSettingChanged,const FConcertClientRecordSetting &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-888399"></a>

## FConcertTakeRecorderClientSessionCustomization::CustomizeDetails

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 20 · prototype

```
void FConcertTakeRecorderClientSessionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0889.md#sym-888396)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-888400"></a>

## FConcertTakeRecorderClientSessionCustomization::UpdateClientSettings

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 24 · prototype

```
void FConcertTakeRecorderClientSessionCustomization::UpdateClientSettings(EConcertClientStatus Status,const FConcertClientRecordSetting & RecordSetting)
```

[Разбор связанной реализации](symbols-0889.md#sym-888392)

Комментарий исходника

```
Updates the internal list of client data. Called whenever an external change is made (e.g. from remote client).
```

<a id="sym-888401"></a>

## FConcertTakeRecorderClientSessionCustomization::PopulateClientList

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 26 · prototype

```
void FConcertTakeRecorderClientSessionCustomization::PopulateClientList()
```

[Разбор связанной реализации](symbols-0889.md#sym-888390)

Комментарий исходника

```
Resets the Clients list. Creates an entry for every client in the session.
```

<a id="sym-888402"></a>

## FConcertTakeRecorderClientSessionCustomization::FindClientSettings

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 29 · prototype

```
const FConcertClientRecordSetting * FConcertTakeRecorderClientSessionCustomization::FindClientSettings(const FGuid & EndpointSettings) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888391)

Комментарий исходника

```
@return The settings saved for the client or nullptr
```

<a id="sym-888403"></a>

## FConcertTakeRecorderClientSessionCustomization::OnRecordSettingChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 31 · function

```
FOnConcertRecordSettingChanged & FConcertTakeRecorderClientSessionCustomization::OnRecordSettingChanged()
```

Границы Ctags · строки 31–31

```
31 Возвращает OnRecordSettingDelegate
```

<a id="sym-888404"></a>

## FConcertTakeRecorderClientSessionCustomization::RecordSettingChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 42 · prototype

```
void FConcertTakeRecorderClientSessionCustomization::RecordSettingChange(const FConcertClientRecordSetting & RecordSetting)
```

[Разбор связанной реализации](symbols-0889.md#sym-888393)

Комментарий исходника

```
Called when a setting is changed by the customization
```

<a id="sym-888405"></a>

## FConcertTakeRecorderClientSessionCustomization::InternalFindClientSettingsIndex

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderClientSessionCustomization.h, строка 45 · prototype

```
int32 FConcertTakeRecorderClientSessionCustomization::InternalFindClientSettingsIndex(const FGuid & ClientEndpointId) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888394)

Комментарий исходника

```
@return The settings saved for the client or nullptr
```

<a id="sym-888406"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogConcertTakeRecorder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-888407"></a>

## FTakeRecorderRecorderManagerGetModule

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 65 · function

```
ITakeRecorderModule & FTakeRecorderRecorderManagerGetModule()
```

Границы Ctags · строки 65–69

```
67 Объявляет — static const FName ModuleName = "TakeRecorder";
68 Возвращает FModuleManager::LoadModuleChecked<ITakeRecorderModule>(ModuleName)
```

<a id="sym-888408"></a>

## FConcertTakeRecorderManager::FConcertTakeRecorderManager

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 71 · function

```
FConcertTakeRecorderManager::FConcertTakeRecorderManager()
```

AST · строки 71–95

```
73 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
75   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
76   Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &FConcertTakeRecorderManager::Register)
77   Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &FConcertTakeRecorderManager::Unregister)
79   Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
81     Вызывает Register(ConcertClientSession.ToSharedRef())
84   Вызывает ConcertClient->OnSessionConnectionChanged().AddRaw(this, &FConcertTakeRecorderManager::OnSessionConnectionChanged)
85   Вызывает RegisterExtensions()
87   Вызывает UTakeRecorder::OnRecordingInitialized().AddRaw(this, &FConcertTakeRecorderManager::OnTakeRecorderInitialized)
88   Объявляет — FTakeRecorderParameterDelegate ParamHandler = FTakeRecorderParameterDelegate::CreateRaw(this, &FConcertTakeRecorderManager::SetupTakeParametersForMultiuser);
89   Вызывает UTakeRecorder::TakeInitializeParameterOverride().RegisterHandler(TEXT("ConcertTakeRecord"), MoveTemp(ParamHandler))
91 Иначе
93   Вызывает ensureAlwaysMsgf(false, TEXT("Could not find MultiUser client when creating ConcertTakeRecorderManager."))
```

<a id="sym-888409"></a>

## FConcertTakeRecorderManager::~FConcertTakeRecorderManager

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 97 · function

```
FConcertTakeRecorderManager::~FConcertTakeRecorderManager()
```

AST · строки 97–110

```
99 Вызывает UTakeRecorder::OnRecordingInitialized().RemoveAll(this)
100 Вызывает UTakeRecorder::TakeInitializeParameterOverride().UnregisterHandler(TEXT("ConcertTakeRecord"))
102 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
104   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
105   Вызывает ConcertClient->OnSessionStartup().RemoveAll(this)
106   Вызывает ConcertClient->OnSessionShutdown().RemoveAll(this)
109 Вызывает UnregisterExtensions()
```

<a id="sym-888410"></a>

## __anon236927bb0111::RegisterObjectCustomizations

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 114 · function

```
void __anon236927bb0111::RegisterObjectCustomizations()
```

AST · строки 114–123

```
116 Объявляет — ITakeRecorderModule& Module = FTakeRecorderRecorderManagerGetModule();
118 Объявляет — UConcertTakeSynchronization* TakeSync = GetMutableDefault<UConcertTakeSynchronization>();
119 Вызывает Module.RegisterExternalObject(TakeSync)
121 Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
122 Вызывает Module.RegisterExternalObject(RecordSettings)
```

<a id="sym-888411"></a>

## __anon236927bb0111::UnregisterObjectCustomizations

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 125 · function

```
void __anon236927bb0111::UnregisterObjectCustomizations()
```

AST · строки 125–134

```
127 Объявляет — ITakeRecorderModule& Module = FTakeRecorderRecorderManagerGetModule();
129 Объявляет — UConcertSessionRecordSettings* Settings = GetMutableDefault<UConcertSessionRecordSettings>();
130 Вызывает Module.UnregisterExternalObject(Settings)
132 Объявляет — UConcertTakeSynchronization * TakeSync = GetMutableDefault<UConcertTakeSynchronization>();
133 Вызывает Module.UnregisterExternalObject(TakeSync)
```

<a id="sym-888412"></a>

## FConcertTakeRecorderManager::Register

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 137 · function

```
void FConcertTakeRecorderManager::Register(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 137–177

```
139 Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Multi-user Take Recorder Session Startup: %ls", *InSession->GetSessionInfo().SessionName)
140 Записывает в WeakSession значение nullptr
142 Если (bConcertUseTakePresetPathForRecord == 0)
147   Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
148   Записывает в Preset значение UTakePreset::AllocateTransientPreset(nullptr)
149   Вызывает check(Preset)
150   Вызывает Preset->CreateLevelSequence()
151   Объявляет — ULevelSequence *LevelSequence = Preset->GetLevelSequence();
152   Вызывает check(LevelSequence)
153   Вызывает LevelSequence->FindOrAddMetaData<UTakeRecorderSources>()
158 Записывает в WeakSession значение InSession
161 Вызывает InSession->RegisterCustomEventHandler<FConcertTakeInitializedEvent>(this, &FConcertTakeRecorderManager::OnTakeInitializedEvent)
162 Вызывает InSession->RegisterCustomEventHandler<FConcertRecordingFinishedEvent>(this, &FConcertTakeRecorderManager::OnRecordingFinishedEvent)
163 Вызывает InSession->RegisterCustomEventHandler<FConcertRecordingCancelledEvent>(this, &FConcertTakeRecorderManager::OnRecordingCancelledEvent)
165 Вызывает InSession->RegisterCustomEventHandler<FConcertRecordSettingsChangeEvent>(this, &FConcertTakeRecorderManager::OnRecordSettingsChangeEvent)
166 Вызывает InSession->RegisterCustomEventHandler<FConcertMultiUserSyncChangeEvent>(this, &FConcertTakeRecorderManager::OnMultiUserSyncChangeEvent)
167 Вызывает InSession->RegisterCustomEventHandler<FConcertRecordingNamedLevelSequenceEvent>(this, &FConcertTakeRecorderManager::OnNamedLevelSequenceEvent)
168 Если (InSession->GetConnectionStatus() == EConcertConnectionStatus::Connected)
170   Вызывает OnSessionConnectionChanged(*InSession, EConcertConnectionStatus::Connected)
173 Если (bConcertEnableTakeRecorderSync > 0)
175   Вызывает RegisterObjectCustomizations()
```

<a id="sym-888413"></a>

## FConcertTakeRecorderManager::Unregister

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 179 · function

```
void FConcertTakeRecorderManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 179–199

```
181 Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Multi-user Take Recorder Session Shutdown: %ls", *InSession->GetSessionInfo().SessionName)
183 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
185   Вызывает check(Session == InSession)
187   Вызывает UnregisterObjectCustomizations()
188   Вызывает Session->UnregisterCustomEventHandler<FConcertRecordingCancelledEvent>(this)
189   Вызывает Session->UnregisterCustomEventHandler<FConcertRecordingFinishedEvent>(this)
190   Вызывает Session->UnregisterCustomEventHandler<FConcertTakeInitializedEvent>(this)
192   Вызывает Session->UnregisterCustomEventHandler<FConcertMultiUserSyncChangeEvent>(this)
193   Вызывает Session->UnregisterCustomEventHandler<FConcertRecordSettingsChangeEvent>(this)
195   Вызывает Session->UnregisterCustomEventHandler<FConcertRecordingNamedLevelSequenceEvent>(this)
197 Записывает в Preset значение nullptr
198 Вызывает WeakSession.Reset()
```

<a id="sym-888414"></a>

## FConcertTakeRecorderManager::FindClientRecorderSetting

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 201 · function

```
const FConcertClientRecordSetting * FConcertTakeRecorderManager::FindClientRecorderSetting(const FGuid & EndpointId) const
```

AST · строки 201–204

```
203 Возвращает Customization ? Customization->FindClientSettings(EndpointId) : nullptr
```

<a id="sym-888415"></a>

## FConcertTakeRecorderManager::EditClientSettings

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 206 · function

```
bool FConcertTakeRecorderManager::EditClientSettings(const FGuid & EndpointId,TFunctionRef<void (FTakeRecordSettings & Settings)> ModifierFunc,TOptional<TFunctionRef<bool (const FTakeRecordSettings & Settings)>> Predicate)
```

AST · строки 206–238

```
212 Объявляет — const FConcertClientRecordSetting* Setting = FindClientRecorderSetting(EndpointId);
213 Если (!Setting)
215   Возвращает false
218 Объявляет — const bool bFailedPredicate = Predicate && !(*Predicate)(Setting->Settings);
219 Если (bFailedPredicate)
221   Возвращает true
226 Объявляет — FConcertClientRecordSetting SettingCopy = *Setting;
227 Вызывает ModifierFunc(SettingCopy.Settings)
230 Вызывает RecordSettingChange(SettingCopy)
232 Если (Customization)
234   Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, SettingCopy)
237 Возвращает true
```

<a id="sym-888416"></a>

## FConcertTakeRecorderManager::RegisterExtensions

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 240 · function

```
void FConcertTakeRecorderManager::RegisterExtensions()
```

AST · строки 240–282

```
242 Объявляет — ITakeRecorderModule& Module = FTakeRecorderRecorderManagerGetModule();
244 Вызывает Module.GetToolbarExtensionGenerators().AddRaw(this, &FConcertTakeRecorderManager::CreateExtensionWidget)
245 Вызывает Module.GetRecordButtonExtensionGenerators().AddRaw(this, &FConcertTakeRecorderManager::CreateRecordButtonOverlay)
246 Вызывает Module.GetRecordErrorCheckGenerator().AddRaw(this, &FConcertTakeRecorderManager::ReportRecordingError)
247 Вызывает Module.GetCanReviewLastRecordedLevelSequenceDelegate().BindRaw(this, &FConcertTakeRecorderManager::CanReviewLastRecordedSequence)
249 Если (GIsEditor)
251   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
253     Объявляет — IConcertClientTransactionBridge* TransactionBridge = ConcertSyncClient->GetTransactionBridge();
254     Вызывает check(TransactionBridge != nullptr)
256     Вызывает TransactionBridge->RegisterTransactionFilter(TEXT("ConcertTakes"), FOnFilterTransactionDelegate::CreateRaw(this, &FConcertTakeRecorderManager::ShouldObjectBeTransacted))
258     Объявляет — IConcertClientPackageBridge* PackageBridge = ConcertSyncClient->GetPackageBridge();
259     Вызывает check(PackageBridge)
260     Вызывает PackageBridge->RegisterPackageFilter(TEXT("ConcertTakes"), FPackageFilterDelegate::CreateRaw(this, &FConcertTakeRecorderManager::ShouldPackageBeFiltered))
261     Вызывает PackageBridge->RegisterPackageHotReloadHint(TEXT("ConcertTakes"), FPackageHotReloadHintDelegate::CreateRaw(this, &FConcertTakeRecorderManager::CanSkipHotReload))
264   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
266   Записывает в TakeSyncDelegate значение FConcertTakeRecorderSynchronizationCustomization::OnSyncPropertyValueChanged().AddRaw( this,&FConcertTakeRecorderManager::OnTakeSyncPropertyChange)
269   Вызывает PropertyEditorModule.RegisterCustomClassLayout( UConcertTakeSynchronization::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda(&MakeShared<FConcertTakeRecorderSynchronizationCustomization>))
273   Вызывает PropertyEditorModule.RegisterCustomClassLayout( UConcertSessionRecordSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([this]() { Customization = MakeShared<FConcertTakeRecorderClientSessionCustomization>(); Customization->OnRecordSettingChanged().AddRaw(this,&FConcertTakeRecorderManager::RecordSettingChange); return Customization->AsShared(); }))
```

<a id="sym-888417"></a>

## FConcertTakeRecorderManager::RegisterExtensions::__anon236927bb0202

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 276 · function

```
FConcertTakeRecorderManager::RegisterExtensions::__anon236927bb0202()
```

Лямбда AST · строки 276–280

```
275 Захват лямбды — [this]
277 Записывает в Customization значение MakeShared<FConcertTakeRecorderClientSessionCustomization>()
278 Вызывает Customization->OnRecordSettingChanged().AddRaw(this,&FConcertTakeRecorderManager::RecordSettingChange)
279 Возвращает Customization->AsShared()
```

<a id="sym-888418"></a>

## FConcertTakeRecorderManager::UnregisterExtensions

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 284 · function

```
void FConcertTakeRecorderManager::UnregisterExtensions()
```

AST · строки 284–321

```
286 Объявляет — ITakeRecorderModule* TakeRecorder = FModuleManager::Get().GetModulePtr<ITakeRecorderModule>("TakeRecorder");
287 Если (TakeRecorder)
289   Вызывает TakeRecorder->GetCanReviewLastRecordedLevelSequenceDelegate().Unbind()
290   Вызывает TakeRecorder->GetToolbarExtensionGenerators().RemoveAll(this)
291   Вызывает TakeRecorder->GetRecordButtonExtensionGenerators().RemoveAll(this)
292   Вызывает TakeRecorder->GetRecordErrorCheckGenerator().RemoveAll(this)
295 Если (GIsEditor)
297   Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor");
298   Если (PropertyEditorModule)
300     Если (UObjectInitialized())
302       Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UConcertTakeSynchronization::StaticClass()->GetFName())
303       Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UConcertSessionRecordSettings::StaticClass()->GetFName())
306     Вызывает FConcertTakeRecorderSynchronizationCustomization::OnSyncPropertyValueChanged().Remove(TakeSyncDelegate)
309   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
311     Объявляет — IConcertClientTransactionBridge* TransactionBridge = ConcertSyncClient->GetTransactionBridge();
312     Вызывает check(TransactionBridge != nullptr)
313     Вызывает TransactionBridge->UnregisterTransactionFilter(TEXT("ConcertTakes"))
315     Объявляет — IConcertClientPackageBridge* PackageBridge = ConcertSyncClient->GetPackageBridge();
316     Вызывает check(PackageBridge != nullptr)
317     Вызывает PackageBridge->UnregisterPackageFilter(TEXT("ConcertTakes"))
318     Вызывает PackageBridge->UnregisterPackageHotReloadHint(TEXT("ConcertTakes"))
```

<a id="sym-888419"></a>

## ConcertTakeManagerHelper::UIVisFromBool

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 325 · function

```
EVisibility ConcertTakeManagerHelper::UIVisFromBool(bool bValue)
```

Выбирает возвращаемое выражение по условию bValue. При истинном условии вычисляется EVisibility::HitTestInvisible, при ложном — EVisibility::Collapsed.

AST · строки 325–328

```
327 Возвращает bValue ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-888420"></a>

## FConcertTakeRecorderManager::ShouldIconBeVisible

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 331 · function

```
bool FConcertTakeRecorderManager::ShouldIconBeVisible() const
```

AST · строки 331–354

```
333 Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
334 Объявляет — UTakePreset* TakePreset = TakeRecorderModule.GetPendingTake();
335 Объявляет — UConcertTakeSynchronization const* TakeSync = GetDefault<UConcertTakeSynchronization>();
337 Если (WeakSession.IsValid() && TakePreset && !bIsRecording && TakeSync->bSyncTakeRecordingTransactions && IsTakeSyncEnabled())
339   Объявляет — bool bShouldSuppressBecauseOfRemoteOpen = false;
340   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
342     Объявляет — const SIZE_T Recorders = CanRecord() + RemoteRecorders();
343     Записывает в bShouldSuppressBecauseOfRemoteOpen значение Recorders > 1 && ConcertSyncClient->GetSequencerManager()->IsSequencerRemoteOpenEnabled()
345   Объявляет — ULevelSequence* LevelSequence = TakePreset->GetLevelSequence();
346   Если (LevelSequence)
348     Объявляет — UTakeRecorderSources* Sources = LevelSequence->FindMetaData<UTakeRecorderSources>();
349     Возвращает !bShouldSuppressBecauseOfRemoteOpen && Sources && Sources->GetSources().Num() > 0
353 Возвращает false
```

<a id="sym-888421"></a>

## FConcertTakeRecorderManager::GetMultiUserIconVisibility

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 356 · function

```
EVisibility FConcertTakeRecorderManager::GetMultiUserIconVisibility() const
```

AST · строки 356–359

```
358 Возвращает ConcertTakeManagerHelper::UIVisFromBool(ShouldIconBeVisible())
```

<a id="sym-888422"></a>

## FConcertTakeRecorderManager::CreateRecordButtonOverlay

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 361 · function

```
void FConcertTakeRecorderManager::CreateRecordButtonOverlay(TArray<TSharedRef<SWidget>> & OutExtensions)
```

AST · строки 361–371

```
363 Вызывает OutExtensions.Add( SNew(SBox) .Visibility_Raw(this, &FConcertTakeRecorderManager::GetMultiUserIconVisibility) [ SNew(SImage) .Image(FConcertTakeRecorderStyle::Get()->GetBrush("Concert.TakeRecorder.SyncTakes.Tiny")) ] )
```

<a id="sym-888423"></a>

## FConcertTakeRecorderManager::CreateExtensionWidget

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 373 · function

```
void FConcertTakeRecorderManager::CreateExtensionWidget(TArray<TSharedRef<SWidget>> & OutExtensions)
```

AST · строки 373–404

```
375 Объявляет — const int ButtonBoxSize = 28;
377 Вызывает OutExtensions.Add( SNew(SBox) .Visibility_Raw(this, &FConcertTakeRecorderManager::HandleTakeSyncButtonVisibility) .WidthOverride(ButtonBoxSize) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ToggleTakeRecorderSyncTooltip", "Toggle Multi-User Take Recorder Sync. If the option is enabled, starting/stopping/canceling a take will be synchronized with other Multi-User clients.")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsChecked_Raw(this, &FConcertTakeRecorderManager::IsTakeSyncChecked) .OnCheckStateChanged_Raw(this, &FConcertTakeRecorderManager::HandleTakeSyncCheckBox) [ SNew(SImage) .Image(FConcertTakeRecorderStyle::Get()->GetBrush("Concert.TakeRecorder.SyncTakes.Small")) ] ] ] )
400 Если (IsTakeSyncEnabled())
402   Вызывает RegisterObjectCustomizations()
```

<a id="sym-888424"></a>

## FConcertTakeRecorderManager::OnTakeRecorderStarted

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 407 · function

```
void FConcertTakeRecorderManager::OnTakeRecorderStarted(UTakeRecorder * TakeRecorder)
```

AST · строки 407–415

```
409 Ветка препроцессора — #if WITH_EDITOR
410   Если (GEngine)
412     Вызывает GEngine->CancelTransaction(0)
```

<a id="sym-888425"></a>

## FConcertTakeRecorderManager::OnTakeRecorderStopped

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 417 · function

```
void FConcertTakeRecorderManager::OnTakeRecorderStopped(UTakeRecorder * TakeRecorder)
```

AST · строки 417–425

```
419 Ветка препроцессора — #if WITH_EDITOR
420   Если (GEngine && GEngine->CanTransact() && WeakSession.IsValid())
422     Вызывает UE_LOGF(LogConcertTakeRecorder, Warning, "A transaction is pending but we are currently stopping a Take Recorder. Transactions during a Recorder Stop can cause asset locking between Multi-user clients.")
```

<a id="sym-888426"></a>

## FConcertTakeRecorderManager::OnTakeRecorderInitialized

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 427 · function

```
void FConcertTakeRecorderManager::OnTakeRecorderInitialized(UTakeRecorder * TakeRecorder)
```

AST · строки 427–500

```
429 Объявляет — UTakeRecorderPanel* Panel = UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel();
430 Если (!Panel)
432   Завершает вызов без значения
435 Вызывает TakeRecorder->OnRecordingFinished().AddRaw(this, &FConcertTakeRecorderManager::OnRecordingFinished)
436 Вызывает TakeRecorder->OnRecordingCancelled().AddRaw(this, &FConcertTakeRecorderManager::OnRecordingCancelled)
437 Вызывает TakeRecorder->OnRecordingStarted().AddRaw(this, &FConcertTakeRecorderManager::OnTakeRecorderStarted)
438 Вызывает TakeRecorder->OnRecordingStopped().AddRaw(this, &FConcertTakeRecorderManager::OnTakeRecorderStopped)
440 Вызывает TakeRecorder->OnStartPlayFrameModified().AddRaw(this, &FConcertTakeRecorderManager::OnFrameAdjustment)
442 Если (IsTakeSyncEnabled() && !bIsRecording && TakeRecorderState.LastStartedTake != TakeRecorder->GetName())
444   Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
446     Если (!CanAnyRecord())
449       Вызывает UMultiUserTakesFunctionLibrary::SetRecordOnClientLocal(true)
452     Записывает в LastLevelSequence значение nullptr
454     Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
455     Объявляет — UTakeMetaData* TakeMetaData = Panel->GetTakeMetaData();
456     Объявляет — UTakePreset* TakePreset = TakeRecorderModule.GetPendingTake();
458     Если (TakeMetaData && TakePreset)
460       Если (bConcertUseTakePresetPathForRecord > 0 && TakePreset->GetOutermost()->IsDirty())
462         Вызывает TakeRecorderModule.OnForceSaveAsPreset().Execute()
463         Если (TakePreset->GetOutermost()->IsDirty())
465           Объявляет — FText WarningMessage(LOCTEXT("Warning_RevertChanges", "Cannot start a synchronized take since there are changes to the take preset. Either revert your changes or save the preset to start a synchronized take."));
466           Вызывает FMessageDialog::Open(EAppMsgType::Ok, WarningMessage)
467           Завершает вызов без значения
471       Если (!CanRecord())
473         Вызывает TakeRecorder->SetDisableSaveTick(true)
475       Иначе
477         Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
479           Вызывает ConcertSyncClient->GetSequencerManager()->SuspendSequencerPacing()
482       Объявляет — FConcertTakeInitializedEvent TakeInitializedEvent;
483       Записывает в TakeInitializedEvent.TakeName значение TakeRecorder->GetName()
484       Записывает в TakeInitializedEvent.TakePresetPath значение TakeMetaData->GetPresetOrigin()->GetPathName()
485       Записывает в TakeInitializedEvent.Settings значение GetDefault<UTakeRecorderUserSettings>()->Settings
486       Записывает в TakeInitializedEvent.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
487       Записывает в TakeInitializedEvent.TakeMetaDataPath значение TakeMetaData->GetPathName()
489       Объявляет — FConcertLocalIdentifierTable InLocalIdentifierTable;
490       Объявляет — FConcertSyncObjectWriter Writer(&InLocalIdentifierTable, TakeMetaData, TakeInitializedEvent.TakeData, true, false);
491       Вызывает Writer.SerializeObject(TakeMetaData)
493       Вызывает InLocalIdentifierTable.GetState(TakeInitializedEvent.IdentifierState)
494       Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Sending custom event to initialize recording.")
495       Вызывает Session->SendCustomEvent(TakeInitializedEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
496       Записывает в bIsRecording значение true
```

<a id="sym-888427"></a>

## FConcertTakeRecorderManager::OnRecordingFinished

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 502 · function

```
void FConcertTakeRecorderManager::OnRecordingFinished(UTakeRecorder * TakeRecorder)
```

AST · строки 502–530

```
504 Если (IsTakeSyncEnabled() && TakeRecorderState.LastStoppedTake != TakeRecorder->GetName())
506   Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
508     Объявляет — FConcertRecordingFinishedEvent RecordingFinishedEvent;
509     Записывает в RecordingFinishedEvent.TakeName значение TakeRecorder->GetName()
510     Вызывает Session->SendCustomEvent(RecordingFinishedEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
512     Если (CanRecord())
514       Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
516         Вызывает ConcertSyncClient->GetSequencerManager()->ResumeSequencerPacing()
519       Записывает в LastLevelSequence значение TakeRecorder->GetSequence()
520       Вызывает check(LastLevelSequence)
521       Объявляет — FConcertRecordingNamedLevelSequenceEvent NamedSequence{LastLevelSequence->GetPathName()};
522       Вызывает Session->SendCustomEvent(NamedSequence, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
527 Вызывает TakeRecorder->OnRecordingFinished().RemoveAll(this)
528 Вызывает TakeRecorder->OnRecordingCancelled().RemoveAll(this)
529 Записывает в bIsRecording значение false
```

<a id="sym-888428"></a>

## FConcertTakeRecorderManager::OnRecordingCancelled

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 532 · function

```
void FConcertTakeRecorderManager::OnRecordingCancelled(UTakeRecorder * TakeRecorder)
```

AST · строки 532–550

```
534 Если (IsTakeSyncEnabled() && TakeRecorderState.LastStoppedTake != TakeRecorder->GetName())
536   Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
538     Объявляет — FConcertRecordingCancelledEvent RecordingCancelledEvent;
539     Записывает в RecordingCancelledEvent.TakeName значение TakeRecorder->GetName()
540     Вызывает Session->SendCustomEvent(RecordingCancelledEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
544 Вызывает TakeRecorder->OnRecordingFinished().RemoveAll(this)
545 Вызывает TakeRecorder->OnRecordingCancelled().RemoveAll(this)
546 Вызывает TakeRecorder->OnRecordingStarted().RemoveAll(this)
547 Вызывает TakeRecorder->OnRecordingFinished().RemoveAll(this)
548 Вызывает TakeRecorder->OnStartPlayFrameModified().RemoveAll(this)
549 Записывает в bIsRecording значение false
```

<a id="sym-888429"></a>

## FConcertTakeRecorderManager::OnFrameAdjustment

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 552 · function

```
void FConcertTakeRecorderManager::OnFrameAdjustment(UTakeRecorder * TakeRecorder,const FFrameNumber & InPlaybackStartFrame)
```

AST · строки 552–564

```
554 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
556   Объявляет — ULevelSequence* LevelSequence = TakeRecorder->GetSequence();
557   Вызывает check(LevelSequence)
559   Объявляет — FConcertSequencerTimeAdjustmentEvent TimeEvent;
560   Записывает в TimeEvent.SequenceObjectPath значение LevelSequence->GetPathName()
561   Записывает в TimeEvent.PlaybackStartFrame значение InPlaybackStartFrame
562   Вызывает Session->SendCustomEvent(TimeEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-888430"></a>

## FConcertTakeRecorderManager::OnTakeInitializedEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 566 · function

```
void FConcertTakeRecorderManager::OnTakeInitializedEvent(const FConcertSessionContext &,const FConcertTakeInitializedEvent & InEvent)
```

AST · строки 566–619

```
568 Записывает в TakeRecorderState.LastStoppedTake значение ""
569 Записывает в TakeRecorderState.LastStartedTake значение InEvent.TakeName
571 Если (IsTakeSyncEnabled() && CanRecord())
573   Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
574   Объявляет — UTakePreset* TakePreset = Preset;
575   Если (bConcertUseTakePresetPathForRecord > 0)
577     Записывает в TakePreset значение Cast<UTakePreset>(StaticLoadObject(UObject::StaticClass(), nullptr, *InEvent.TakePresetPath))
580   Если (TakePreset && TakePreset->GetLevelSequence())
583     Объявляет — UTakeRecorder* ActiveTakeRecorder = UTakeRecorder::GetActiveRecorder();
584     Если (ActiveTakeRecorder && ActiveTakeRecorder->GetState() == ETakeRecorderState::Started)
586       Вызывает ActiveTakeRecorder->Stop()
589     Объявляет — UTakeMetaData* TakeMetadata = NewObject<UTakeMetaData>(GetTransientPackage(), NAME_None, EObjectFlags::RF_Transient);
591     Объявляет — FConcertLocalIdentifierTable Table(InEvent.IdentifierState);
592     Объявляет — FConcertSyncWorldRemapper Remapper(InEvent.TakeMetaDataPath, TakeMetadata->GetPathName());
593     Объявляет — FConcertSyncObjectReader Reader(&Table, MoveTemp(Remapper), nullptr, TakeMetadata, InEvent.TakeData);
594     Вызывает Reader.SerializeObject(TakeMetadata)
596     Объявляет — ULevelSequence* LevelSequence = TakePreset->GetLevelSequence();
597     Объявляет — UTakeRecorderSources* Sources = LevelSequence->FindMetaData<UTakeRecorderSources>();
599     Объявляет — FTakeRecorderParameters DefaultParams;
600     Записывает в DefaultParams.User значение InEvent.Settings
601     Записывает в DefaultParams.Project значение InEvent.Project
603     Объявляет — UTakeRecorder* NewRecorder = NewObject<UTakeRecorder>(GetTransientPackage(), NAME_None, RF_Transient);
605     Записывает в LastLevelSequence значение nullptr
607     Записывает в bIsRecording значение NewRecorder->Initialize(LevelSequence, Sources, TakeMetadata, DefaultParams)
608     Если (bIsRecording)
610       Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Take initialized for recording by multi-user event.")
612     Иначе
614       Вызывает UE_LOGF(LogConcertTakeRecorder, Error, "Failed to initialize for recording by multi-user event.")
```

<a id="sym-888431"></a>

## FConcertTakeRecorderManager::OnRecordingFinishedEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 621 · function

```
void FConcertTakeRecorderManager::OnRecordingFinishedEvent(const FConcertSessionContext &,const FConcertRecordingFinishedEvent & InEvent)
```

AST · строки 621–641

```
623 Если (IsTakeSyncEnabled())
625   Записывает в TakeRecorderState.LastStoppedTake значение InEvent.TakeName
627   Если (UTakeRecorder* ActiveTakeRecorder = UTakeRecorder::GetActiveRecorder())
629     Если (bIsRecording)
631       Записывает в LastLevelSequence значение ActiveTakeRecorder->GetSequence()
632       Вызывает check(LastLevelSequence)
633       Объявляет — FConcertRecordingNamedLevelSequenceEvent NamedSequence{LastLevelSequence->GetPathName()};
634       Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
635       Вызывает Session->SendCustomEvent(NamedSequence, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
637     Вызывает ActiveTakeRecorder->Stop()
638     Записывает в bIsRecording значение false
```

<a id="sym-888432"></a>

## FConcertTakeRecorderManager::OnRecordingCancelledEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 643 · function

```
void FConcertTakeRecorderManager::OnRecordingCancelledEvent(const FConcertSessionContext &,const FConcertRecordingCancelledEvent & InEvent)
```

AST · строки 643–654

```
645 Если (IsTakeSyncEnabled())
647   Записывает в TakeRecorderState.LastStoppedTake значение InEvent.TakeName
648   Если (UTakeRecorder* ActiveTakeRecorder = UTakeRecorder::GetActiveRecorder())
650     Вызывает ActiveTakeRecorder->Stop()
651     Записывает в bIsRecording значение false
```

<a id="sym-888433"></a>

## FConcertTakeRecorderManager::OnRecordSettingsChangeEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 656 · function

```
void FConcertTakeRecorderManager::OnRecordSettingsChangeEvent(const FConcertSessionContext &,const FConcertRecordSettingsChangeEvent & InEvent)
```

AST · строки 656–690

```
658 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
659 Если (Session.IsValid())
661   Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
663   Если (InEvent.EndpointId == Session->GetSessionClientEndpointId())
665     Записывает в RecordSettings->LocalSettings значение InEvent.Settings
666     Если (Customization.IsValid())
668       Объявляет — FConcertClientRecordSetting Item;
669       Записывает в Item.Details.ClientEndpointId значение InEvent.EndpointId
670       Записывает в Item.Settings значение InEvent.Settings
671       Записывает в Item.bTakeSyncEnabled значение GetDefault<UConcertTakeSynchronization>()->bSyncTakeRecordingTransactions
672       Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
675   Иначе
677     Перебор — for(FConcertClientRecordSetting& Item : RecordSettings->RemoteSettings)
679       Если (Item.Details.ClientEndpointId == InEvent.EndpointId)
681         Записывает в Item.Settings значение InEvent.Settings
682         Если (Customization.IsValid())
684           Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
```

<a id="sym-888434"></a>

## FConcertTakeRecorderManager::OnTakeSyncPropertyChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 692 · function

```
void FConcertTakeRecorderManager::OnTakeSyncPropertyChange(bool Value)
```

AST · строки 692–715

```
694 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
695 Если (Session.IsValid())
697   Объявляет — FConcertMultiUserSyncChangeEvent OutEvent;
698   Записывает в OutEvent.EndpointId значение Session->GetSessionClientEndpointId()
699   Записывает в OutEvent.bSyncTakeRecordingTransactions значение Value
701   Вызывает Session->SendCustomEvent(OutEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
703   Если (Customization.IsValid())
705     Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
706     Объявляет — FConcertClientRecordSetting Item;
707     Записывает в Item.Details.ClientEndpointId значение Session->GetSessionClientEndpointId()
708     Записывает в Item.Settings значение RecordSettings->LocalSettings
709     Записывает в Item.bTakeSyncEnabled значение Value
710     Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
713 Объявляет — UConcertTakeSynchronization* Sync = GetMutableDefault<UConcertTakeSynchronization>();
714 Вызывает Sync->SaveConfig()
```

<a id="sym-888435"></a>

## FConcertTakeRecorderManager::OnMultiUserSyncChangeEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 717 · function

```
void FConcertTakeRecorderManager::OnMultiUserSyncChangeEvent(const FConcertSessionContext &,const FConcertMultiUserSyncChangeEvent & InEvent)
```

AST · строки 717–736

```
719 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
720 Если (Session.IsValid())
722   Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
723   Перебор — for(FConcertClientRecordSetting& Item : RecordSettings->RemoteSettings)
725     Если (Item.Details.ClientEndpointId == InEvent.EndpointId && Item.bTakeSyncEnabled != InEvent.bSyncTakeRecordingTransactions)
728       Записывает в Item.bTakeSyncEnabled значение InEvent.bSyncTakeRecordingTransactions
729       Если (Customization.IsValid())
731         Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
```

<a id="sym-888436"></a>

## FConcertTakeRecorderManager::OnSessionClientChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 738 · function

```
void FConcertTakeRecorderManager::OnSessionClientChanged(IConcertClientSession & Session,EConcertClientStatus ClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

AST · строки 738–779

```
740 Вызывает check(WeakSession.IsValid())
742 Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
743 Объявляет — TArray<FConcertClientRecordSetting>& Clients = RecordSettings->RemoteSettings;
745 Объявляет — int32 Index = Clients.IndexOfByPredicate([&InClientInfo](const FConcertClientRecordSetting& Setting) { return Setting.Details.ClientEndpointId == InClientInfo.ClientEndpointId; });
749 Выбор ветви — switch(ClientStatus)
751   Ветка EConcertClientStatus::Connected
753     Вызывает check(Index == INDEX_NONE)
754     Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Session Client Change: %ls Connected.", *InClientInfo.ClientInfo.DisplayName)
755     Объявляет — FConcertClientRecordSetting RecordSetting;
756     Записывает в RecordSetting.Details значение InClientInfo
757     Вызывает Clients.Emplace(MoveTemp(RecordSetting))
759     Вызывает SendInitialState(Session)
761     Выходит из ближайшего цикла или switch — break;
762   Ветка EConcertClientStatus::Disconnected
763     Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Session Client Change: %ls Disconnected.", *InClientInfo.ClientInfo.DisplayName)
764     Выходит из ближайшего цикла или switch — break;
765   Ветка EConcertClientStatus::Updated
766     Выходит из ближайшего цикла или switch — break;
767 Операция — ;
769 Если (Customization.IsValid())
771   Вызывает Customization->UpdateClientSettings(ClientStatus, Index == INDEX_NONE ? Clients.Last() : Clients[Index] )
774 Если (ClientStatus == EConcertClientStatus::Disconnected && Index != INDEX_NONE)
776   Вызывает Clients.RemoveAt(Index)
778 Вызывает RecordSettings->SaveConfig()
```

<a id="sym-888437"></a>

## FConcertTakeRecorderManager::OnSessionClientChanged::__anon236927bb0302

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 745 · function

```
FConcertTakeRecorderManager::OnSessionClientChanged::__anon236927bb0302(const FConcertClientRecordSetting& Setting)
```

Лямбда AST · строки 745–747

```
745 Захват лямбды — [&InClientInfo]
746 Возвращает Setting.Details.ClientEndpointId == InClientInfo.ClientEndpointId
```

<a id="sym-888438"></a>

## FConcertTakeRecorderManager::DisconnectFromSession

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 781 · function

```
void FConcertTakeRecorderManager::DisconnectFromSession()
```

AST · строки 781–788

```
783 Вызывает check(WeakSession.IsValid())
785 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
786 Вызывает Session->OnSessionClientChanged().Remove(ClientChangeDelegate)
```

<a id="sym-888439"></a>

## FConcertTakeRecorderManager::ConnectToSession

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 790 · function

```
void FConcertTakeRecorderManager::ConnectToSession(IConcertClientSession & InSession)
```

AST · строки 790–798

```
792 Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Multi-user Take Recorder Connected to Session: %ls", *InSession.GetSessionInfo().SessionName)
794 Записывает в ClientChangeDelegate значение InSession.OnSessionClientChanged().AddRaw(this, &FConcertTakeRecorderManager::OnSessionClientChanged)
796 Вызывает SendInitialState(InSession)
797 Вызывает UpdateSessionClientList()
```

<a id="sym-888440"></a>

## FConcertTakeRecorderManager::OnSessionConnectionChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 800 · function

```
void FConcertTakeRecorderManager::OnSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

AST · строки 800–821

```
802 Если (ConnectionStatus == EConcertConnectionStatus::Connected)
804   Вызывает DisconnectFromSession()
805   Вызывает ConnectToSession(InSession)
807 Иначе
807   Если (ConnectionStatus == EConcertConnectionStatus::Disconnecting)
809     Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Multi-user Take Recorder Disconnecting from Session: %ls", *InSession.GetSessionInfo().SessionName)
810     Вызывает DisconnectFromSession()
813 Если (UTakeRecorder* ActiveTakeRecorder = UTakeRecorder::GetActiveRecorder())
815   Объявляет — ETakeRecorderState ActiveState = ActiveTakeRecorder->GetState();
816   Если (ActiveState != ETakeRecorderState::Stopped && ActiveState != ETakeRecorderState::Cancelled)
818     Вызывает ActiveTakeRecorder->Cancel()
```

<a id="sym-888441"></a>

## FConcertTakeRecorderManager::ReportRecordingError

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 823 · function

```
void FConcertTakeRecorderManager::ReportRecordingError(FText & OutputError)
```

AST · строки 823–837

```
825 Объявляет — const SIZE_T Recorders = CanRecord() + RemoteRecorders();
826 Если (WeakSession.IsValid() && IsTakeSyncEnabled() && Recorders > 1)
828   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
830     Объявляет — const bool bIsRemoteOpenEnabled = ConcertSyncClient->GetSequencerManager()->IsSequencerRemoteOpenEnabled();
831     Если (bIsRemoteOpenEnabled)
833       Записывает в OutputError значение LOCTEXT("ErrorWidget_RemoteOpenEnabled", "Sequencer remote open is enabled. It is recommended you disable this when recording on multiple clients.")
```

<a id="sym-888442"></a>

## FConcertTakeRecorderManager::CanAnyRecord

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 839 · function

```
bool FConcertTakeRecorderManager::CanAnyRecord() const
```

AST · строки 839–848

```
841 Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
842 Объявляет — bool bCanRecord = CanRecord();
843 Перебор — for( const FConcertClientRecordSetting& Remote : RecordSettings->RemoteSettings )
845   Записывает в bCanRecord значение bCanRecord || Remote.Settings.bRecordOnClient
847 Возвращает bCanRecord
```

<a id="sym-888443"></a>

## FConcertTakeRecorderManager::CanRecord

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 850 · function

```
bool FConcertTakeRecorderManager::CanRecord() const
```

AST · строки 850–855

```
852 Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
853 Объявляет — UConcertTakeSynchronization const* TakeSync = GetDefault<UConcertTakeSynchronization>();
854 Возвращает TakeSync->bSyncTakeRecordingTransactions && RecordSettings->LocalSettings.bRecordOnClient
```

<a id="sym-888444"></a>

## FConcertTakeRecorderManager::IsTakeSyncEnabled

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 857 · function

```
bool FConcertTakeRecorderManager::IsTakeSyncEnabled() const
```

Результат определяет оператор > для левого операнда bConcertEnableTakeRecorderSync и правого операнда 0.

AST · строки 857–860

```
859 Возвращает bConcertEnableTakeRecorderSync > 0
```

<a id="sym-888445"></a>

## FConcertTakeRecorderManager::IsTakeSyncChecked

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 862 · function

```
ECheckBoxState FConcertTakeRecorderManager::IsTakeSyncChecked() const
```

AST · строки 862–865

```
864 Возвращает IsTakeSyncEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-888446"></a>

## FConcertTakeRecorderManager::HandleTakeSyncCheckBox

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 867 · function

```
void FConcertTakeRecorderManager::HandleTakeSyncCheckBox(ECheckBoxState State) const
```

AST · строки 867–879

```
869 Если (State == ECheckBoxState::Checked)
871   Записывает в bConcertEnableTakeRecorderSync значение 1
872   Вызывает RegisterObjectCustomizations()
874 Иначе
876   Вызывает UnregisterObjectCustomizations()
877   Записывает в bConcertEnableTakeRecorderSync значение 0
```

<a id="sym-888447"></a>

## FConcertTakeRecorderManager::HandleTakeSyncButtonVisibility

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 881 · function

```
EVisibility FConcertTakeRecorderManager::HandleTakeSyncButtonVisibility() const
```

AST · строки 881–884

```
883 Возвращает WeakSession.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-888448"></a>

## FConcertTakeRecorderManager::SendInitialState

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 886 · function

```
void FConcertTakeRecorderManager::SendInitialState(IConcertClientSession & Session)
```

AST · строки 886–899

```
888 Объявляет — UConcertSessionRecordSettings const* Record = GetDefault<UConcertSessionRecordSettings>();
889 Объявляет — FConcertRecordSettingsChangeEvent OutEvent;
890 Записывает в OutEvent.Settings значение Record->LocalSettings
891 Записывает в OutEvent.EndpointId значение Session.GetSessionClientEndpointId()
892 Вызывает Session.SendCustomEvent(OutEvent, Session.GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
894 Объявляет — UConcertTakeSynchronization const* TakeSync = GetDefault<UConcertTakeSynchronization>();
895 Объявляет — FConcertMultiUserSyncChangeEvent TakeSyncEvent;
896 Записывает в TakeSyncEvent.EndpointId значение OutEvent.EndpointId
897 Записывает в TakeSyncEvent.bSyncTakeRecordingTransactions значение TakeSync->bSyncTakeRecordingTransactions
898 Вызывает Session.SendCustomEvent(TakeSyncEvent, Session.GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-888449"></a>

## FConcertTakeRecorderManager::RecordSettingChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 901 · function

```
void FConcertTakeRecorderManager::RecordSettingChange(const FConcertClientRecordSetting & RecordSetting)
```

AST · строки 901–968

```
903 Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Record Setting Changed")
905 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
906 Если (Session.IsValid())
908   Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
909   Если (RecordSetting.Details.ClientEndpointId == Session->GetSessionClientEndpointId())
911     Записывает в RecordSettings->LocalSettings значение RecordSetting.Settings
913   Иначе
915     Перебор — for(FConcertClientRecordSetting& Item : RecordSettings->RemoteSettings)
917       Если (Item.Details.ClientEndpointId == RecordSetting.Details.ClientEndpointId)
919         Записывает в Item.Settings значение RecordSetting.Settings
924   Вызывает RecordSettings->SaveConfig()
925   Объявляет — const SIZE_T Recorders = CanRecord() + RemoteRecorders();
926   Если (!bHaveWarned && Recorders > 1)
928     Объявляет — FText ErrorText = LOCTEXT("ToggleTakeRecorderWarnNameTooltip", "Multiple machines are recording. To prevent name conflicts, the multi-user name will be appended to the take path.");
930     Объявляет — FNotificationInfo Info(ErrorText);
931     Записывает в Info.ExpireDuration значение 5.0f
932     Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_None)
935     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
937       Объявляет — const bool bRemoteOpen = ConcertSyncClient->GetSequencerManager() && ConcertSyncClient->GetSequencerManager()->IsSequencerRemoteOpenEnabled();
938       Если (bRemoteOpen)
940         Объявляет — FText ShouldDisableErrorText = LOCTEXT("ShouldDisableSequencerRemoteOpen", "When multiple machines are recording, it is recommended that you disable sequencer remote open.");
942         Объявляет — FNotificationInfo SequencerOpenInfo(ShouldDisableErrorText);
943         Записывает в SequencerOpenInfo.ExpireDuration значение 10.0f
944         Записывает в SequencerOpenInfo.HyperlinkText значение LOCTEXT("DisableRemoteOpen", "Disable sequencer remote open.")
945         Записывает в SequencerOpenInfo.Hyperlink значение FSimpleDelegate::CreateLambda([this, ConcertSyncClient]() { if (ConcertSyncClient && ConcertSyncClient->GetSequencerManager()) { ConcertSyncClient->GetSequencerManager()->SetSequencerRemoteOpen(false); } })
952         Вызывает FSlateNotificationManager::Get().AddNotification(SequencerOpenInfo)
956     Записывает в bHaveWarned значение true
959   Если (Recorders == 1)
961     Записывает в bHaveWarned значение false
963   Объявляет — FConcertRecordSettingsChangeEvent OutEvent;
964   Записывает в OutEvent.Settings значение RecordSetting.Settings
965   Записывает в OutEvent.EndpointId значение RecordSetting.Details.ClientEndpointId
966   Вызывает Session->SendCustomEvent(OutEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-888450"></a>

## FConcertTakeRecorderManager::RecordSettingChange::__anon236927bb0402

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 945 · function

```
FConcertTakeRecorderManager::RecordSettingChange::__anon236927bb0402()
```

Лямбда AST · строки 945–950

```
945 Захват лямбды — [this, ConcertSyncClient]
946 Если (ConcertSyncClient && ConcertSyncClient->GetSequencerManager())
948   Вызывает ConcertSyncClient->GetSequencerManager()->SetSequencerRemoteOpen(false)
```

<a id="sym-888451"></a>

## FConcertTakeRecorderManager::AddRemoteClient

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 970 · function

```
void FConcertTakeRecorderManager::AddRemoteClient(const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 970–977

```
972 Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
973 Объявляет — FConcertClientRecordSetting Setting;
974 Записывает в Setting.Details значение ClientInfo
976 Вызывает RecordSettings->RemoteSettings.Emplace(MoveTemp(Setting))
```

<a id="sym-888452"></a>

## FConcertTakeRecorderManager::UpdateSessionClientList

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 979 · function

```
void FConcertTakeRecorderManager::UpdateSessionClientList()
```

AST · строки 979–1002

```
981 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
983 Вызывает check(Session.IsValid())
985 Объявляет — TArray<FConcertSessionClientInfo> ConnectedClients = Session->GetSessionClients();
987 Объявляет — UConcertSessionRecordSettings* RecordSettings = GetMutableDefault<UConcertSessionRecordSettings>();
988 Вызывает RecordSettings->RemoteSettings.Reset()
989 Вызывает RecordSettings->RemoteSettings.Reserve(ConnectedClients.Num())
991 Перебор — for (FConcertSessionClientInfo& Client : ConnectedClients)
993   Вызывает UE_LOGF(LogConcertTakeRecorder, Display, "Session Client Add->%ls", *Client.ToDisplayString().ToString())
994   Вызывает AddRemoteClient(Client)
997 Если (Customization)
999   Вызывает Customization->PopulateClientList()
1001 Вызывает RecordSettings->SaveConfig()
```

<a id="sym-888453"></a>

## UE::TakeRecorderManager::Private::IsDuplicateRemoteName

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1006 · function

```
bool UE::TakeRecorderManager::Private::IsDuplicateRemoteName(const FString & LocalDisplayName)
```

AST · строки 1006–1021

```
1008 Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
1009 Объявляет — SIZE_T Num = Algo::CountIf( RecordSettings->RemoteSettings, [LocalDisplayName](const FConcertClientRecordSetting& Remote) { if (Remote.Settings.bRecordOnClient && Remote.Details.ClientInfo.DisplayName == LocalDisplayName) { return true; } return false; });
1020 Возвращает Num > 0
```

<a id="sym-888454"></a>

## UE::TakeRecorderManager::Private::IsDuplicateRemoteName::__anon236927bb0502

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1012 · function

```
UE::TakeRecorderManager::Private::IsDuplicateRemoteName::__anon236927bb0502(const FConcertClientRecordSetting& Remote)
```

Лямбда AST · строки 1012–1019

```
1011 Захват лямбды — [LocalDisplayName]
1013 Если (Remote.Settings.bRecordOnClient && Remote.Details.ClientInfo.DisplayName == LocalDisplayName)
1016   Возвращает true
1018 Возвращает false
```

<a id="sym-888455"></a>

## FConcertTakeRecorderManager::ShouldPackageBeFiltered

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1025 · function

```
EPackageFilterResult FConcertTakeRecorderManager::ShouldPackageBeFiltered(const FConcertPackageInfo & InPackageInfo)
```

AST · строки 1025–1042

```
1027 Объявляет — bool bShouldFilter = false;
1028 Объявляет — FString FullName = InPackageInfo.PackageName.ToString();
1029 Если (IsTakeSyncEnabled() && WeakSession.IsValid() && !CanRecord() && bSkipPackageFilter == 0)
1031   Объявляет — FTakeRecorderProjectParameters Project = GetDefault<UTakeRecorderProjectSettings>()->Settings;
1032   Если ( ( FullName.Contains(Project.RootTakeSaveDir.Path) || FullName.Contains(Project.GetResolvedRootTakeSaveDir())) && FullName.Contains(UE::TakeRecorderManager::Private::TempPostfix))
1036     Записывает в bShouldFilter значение true
1039 Объявляет — FString YesOrNo = bShouldFilter ? TEXT("Yes") : TEXT("UseDefault");
1040 Вызывает UE_LOGF(LogConcertTakeRecorder, Verbose, "Considering package %ls for filtering: %ls", *FullName, *YesOrNo)
1041 Возвращает bShouldFilter ? EPackageFilterResult::Exclude : EPackageFilterResult::UseDefault
```

<a id="sym-888456"></a>

## FConcertTakeRecorderManager::CanSkipHotReload

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1044 · function

```
bool FConcertTakeRecorderManager::CanSkipHotReload(const FConcertPackageInfo & InPackageInfo)
```

AST · строки 1044–1053

```
1046 Если (IsTakeSyncEnabled() && WeakSession.IsValid() && CanRecord() && bEnableSkipHotReloadHint > 0)
1048   Объявляет — FTakeRecorderProjectParameters Project = GetDefault<UTakeRecorderProjectSettings>()->Settings;
1049   Объявляет — FString FullName = InPackageInfo.PackageName.ToString();
1050   Возвращает FullName.Contains(Project.RootTakeSaveDir.Path)
1052 Возвращает false
```

<a id="sym-888457"></a>

## FConcertTakeRecorderManager::ShouldObjectBeTransacted

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1055 · function

```
ETransactionFilterResult FConcertTakeRecorderManager::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs)
```

AST · строки 1055–1079

```
1057 Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
1059 Объявляет — UTakePreset* TakePreset = Preset;
1060 Если (WeakSession.IsValid() && TakePreset && RecordSettings->LocalSettings.bTransactSources && FilterArgs.Package && TakePreset->GetOutermost()->GetFName() == FilterArgs.Package->GetFName())
1066   Возвращает ETransactionFilterResult::IncludeObject
1069 Объявляет — UConcertTakeSynchronization const* TakeSync = GetDefault<UConcertTakeSynchronization>();
1070 Если (WeakSession.IsValid() && TakeSync->bTransactTakeMetadata && FilterArgs.ObjectToFilter && FilterArgs.ObjectToFilter->IsA<UTakeMetaData>())
1075   Возвращает ETransactionFilterResult::IncludeObject
1078 Возвращает ETransactionFilterResult::UseDefault
```

<a id="sym-888458"></a>

## FConcertTakeRecorderManager::RemoteRecorders

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1081 · function

```
SIZE_T FConcertTakeRecorderManager::RemoteRecorders() const
```

AST · строки 1081–1090

```
1083 Объявляет — UConcertSessionRecordSettings const* RecordSettings = GetDefault<UConcertSessionRecordSettings>();
1084 Объявляет — SIZE_T Num = Algo::CountIf(RecordSettings->RemoteSettings, [](const FConcertClientRecordSetting& Remote) { return Remote.Settings.bRecordOnClient; });
1089 Возвращает Num
```

<a id="sym-888459"></a>

## FConcertTakeRecorderManager::RemoteRecorders::__anon236927bb0602

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1086 · function

```
FConcertTakeRecorderManager::RemoteRecorders::__anon236927bb0602(const FConcertClientRecordSetting& Remote)
```

Лямбда AST · строки 1086–1088

```
1085 Захват лямбды — []
1087 Возвращает Remote.Settings.bRecordOnClient
```

<a id="sym-888460"></a>

## FConcertTakeRecorderManager::SetupTakeParametersForMultiuser

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1092 · function

```
FTakeRecorderParameters FConcertTakeRecorderManager::SetupTakeParametersForMultiuser(const FTakeRecorderParameters & Input)
```

AST · строки 1092–1123

```
1094 Если (IsTakeSyncEnabled() && WeakSession.IsValid())
1096   Если (CanRecord() && RemoteRecorders() > 0)
1098     Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
1099     Объявляет — FString LocalName = Session->GetLocalClientInfo().DisplayName;
1100     Если (UE::TakeRecorderManager::Private::IsDuplicateRemoteName(LocalName))
1102       Объявляет — static FString RandomSessionId = FGuid::NewGuid().ToString(EGuidFormats::Short);
1104       Записывает в LocalName значение LocalName + "_" + RandomSessionId
1107     Объявляет — FString Name = UPackageTools::SanitizePackageName(LocalName);
1108     Вызывает Name.RemoveSpacesInline()
1109     Объявляет — FTakeRecorderParameters Output = Input;
1110     Записывает в Output.Project.TakeSaveDir значение Input.Project.TakeSaveDir + "_" + Name
1111     Возвращает Output
1113   Иначе
1113     Если (!CanRecord())
1115       Объявляет — FTakeRecorderParameters Output = Input;
1116       Записывает в Output.Project.TakeSaveDir значение Input.Project.TakeSaveDir + UE::TakeRecorderManager::Private::TempPostfix
1117       Записывает в Output.User.bSaveRecordedAssets значение false
1118       Возвращает Output
1122 Возвращает Input
```

<a id="sym-888461"></a>

## FConcertTakeRecorderManager::OnNamedLevelSequenceEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1125 · function

```
void FConcertTakeRecorderManager::OnNamedLevelSequenceEvent(const FConcertSessionContext &,const FConcertRecordingNamedLevelSequenceEvent & InEvent)
```

Выполняет присваивание LastLevelSequencePath из InEvent.LevelSequencePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1125–1128

```
1127 Записывает в LastLevelSequencePath значение InEvent.LevelSequencePath
```

<a id="sym-888462"></a>

## FConcertTakeRecorderManager::CanReviewLastRecordedSequence

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.cpp, строка 1130 · function

```
bool FConcertTakeRecorderManager::CanReviewLastRecordedSequence() const
```

AST · строки 1130–1156

```
1132 Если (WeakSession.IsValid())
1138   Если (!LastLevelSequencePath.IsEmpty())
1140     Объявляет — FString PackageName;
1141     Объявляет — FString AssetName;
1142     Вызывает LastLevelSequencePath.Split(TEXT("."), &PackageName, &AssetName)
1143     Если (FPackageName::DoesPackageExist(PackageName, nullptr))
1145       Записывает в LastLevelSequence значение LoadObject<ULevelSequence>(nullptr, *LastLevelSequencePath)
1147       Объявляет — ITakeRecorderModule& Module = FTakeRecorderRecorderManagerGetModule();
1148       Вызывает Module.GetLastLevelSequenceProvider().ExecuteIfBound(LastLevelSequence)
1150       Вызывает LastLevelSequencePath.Reset()
1153   Возвращает LastLevelSequence != nullptr
1155 Возвращает true
```

<a id="sym-888463"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 39 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConcertTakeRecorder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-888464"></a>

## FConcertTakeRecorderManager::FConcertTakeRecorderManager

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 50 · prototype

```
FConcertTakeRecorderManager::FConcertTakeRecorderManager()
```

[Разбор связанной реализации](symbols-0889.md#sym-888408)

Комментарий исходника

```
Registers TakeRecorderInitialized handler with the take recorder module
```

<a id="sym-888465"></a>

## FConcertTakeRecorderManager::Register

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 59 · prototype

```
void FConcertTakeRecorderManager::Register(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0889.md#sym-888412)

Комментарий исходника

```
Register all custom take recorder events for the specified client session

@param InSession	The client session to register custom events with
```

<a id="sym-888466"></a>

## FConcertTakeRecorderManager::Unregister

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 65 · prototype

```
void FConcertTakeRecorderManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0889.md#sym-888413)

Комментарий исходника

```
Unregister previously registered custom take recorder events from the specified client session

@param InSession The client session to unregister custom events from
```

<a id="sym-888467"></a>

## FConcertTakeRecorderManager::FindClientRecorderSetting

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 68 · prototype

```
const FConcertClientRecordSetting * FConcertTakeRecorderManager::FindClientRecorderSetting(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888414)

Комментарий исходника

```
Attempts the client recorder settings for the given client. The other clients inform us when they are changed so they are somewhat in sync. Nullptr if the client is unknown.
```

<a id="sym-888468"></a>

## FConcertTakeRecorderManager::EditClientSettings

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 73 · prototype

```
bool FConcertTakeRecorderManager::EditClientSettings(const FGuid & EndpointId,TFunctionRef<void (FTakeRecordSettings & Settings)> ModifierFunc,TOptional<TFunctionRef<bool (const FTakeRecordSettings & Settings)>> Predicate={} )
```

[Разбор связанной реализации](symbols-0889.md#sym-888415)

Комментарий исходника

```
Modifies the settings of a client, if the client exists. Subsequently updates all the relevant systems of the change.
@return Whether the client was found.
```

<a id="sym-888469"></a>

## FConcertTakeRecorderManager::OnTakeRecorderInitialized

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 81 · prototype

```
void FConcertTakeRecorderManager::OnTakeRecorderInitialized(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0889.md#sym-888426)

Комментарий исходника

```
~ Take recorder delegate handlers
```

<a id="sym-888470"></a>

## FConcertTakeRecorderManager::OnRecordingFinished

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 82 · prototype

```
void FConcertTakeRecorderManager::OnRecordingFinished(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0889.md#sym-888427)

<a id="sym-888471"></a>

## FConcertTakeRecorderManager::OnRecordingCancelled

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 83 · prototype

```
void FConcertTakeRecorderManager::OnRecordingCancelled(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0889.md#sym-888428)

<a id="sym-888472"></a>

## FConcertTakeRecorderManager::OnTakeRecorderStarted

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 84 · prototype

```
void FConcertTakeRecorderManager::OnTakeRecorderStarted(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0889.md#sym-888424)

<a id="sym-888473"></a>

## FConcertTakeRecorderManager::OnTakeRecorderStopped

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 85 · prototype

```
void FConcertTakeRecorderManager::OnTakeRecorderStopped(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0889.md#sym-888425)

<a id="sym-888474"></a>

## FConcertTakeRecorderManager::OnFrameAdjustment

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 87 · prototype

```
void FConcertTakeRecorderManager::OnFrameAdjustment(UTakeRecorder * TakeRecorder,const FFrameNumber & InPlaybackStartFrame)
```

[Разбор связанной реализации](symbols-0889.md#sym-888429)

<a id="sym-888475"></a>

## FConcertTakeRecorderManager::OnTakeInitializedEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 90 · prototype

```
void FConcertTakeRecorderManager::OnTakeInitializedEvent(const FConcertSessionContext &,const FConcertTakeInitializedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0889.md#sym-888430)

Комментарий исходника

```
~ Concert event handlers
```

<a id="sym-888476"></a>

## FConcertTakeRecorderManager::OnRecordingFinishedEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 91 · prototype

```
void FConcertTakeRecorderManager::OnRecordingFinishedEvent(const FConcertSessionContext &,const FConcertRecordingFinishedEvent &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888431)

<a id="sym-888477"></a>

## FConcertTakeRecorderManager::OnRecordingCancelledEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 92 · prototype

```
void FConcertTakeRecorderManager::OnRecordingCancelledEvent(const FConcertSessionContext &,const FConcertRecordingCancelledEvent &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888432)

<a id="sym-888478"></a>

## FConcertTakeRecorderManager::OnRecordSettingsChangeEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 94 · prototype

```
void FConcertTakeRecorderManager::OnRecordSettingsChangeEvent(const FConcertSessionContext &,const FConcertRecordSettingsChangeEvent &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888433)

<a id="sym-888479"></a>

## FConcertTakeRecorderManager::OnMultiUserSyncChangeEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 95 · prototype

```
void FConcertTakeRecorderManager::OnMultiUserSyncChangeEvent(const FConcertSessionContext &,const FConcertMultiUserSyncChangeEvent &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888435)

<a id="sym-888480"></a>

## FConcertTakeRecorderManager::OnNamedLevelSequenceEvent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 97 · prototype

```
void FConcertTakeRecorderManager::OnNamedLevelSequenceEvent(const FConcertSessionContext &,const FConcertRecordingNamedLevelSequenceEvent &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888461)

<a id="sym-888481"></a>

## FConcertTakeRecorderManager::OnSessionClientChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 99 · prototype

```
void FConcertTakeRecorderManager::OnSessionClientChanged(IConcertClientSession &,EConcertClientStatus ClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

[Разбор связанной реализации](symbols-0889.md#sym-888436)

<a id="sym-888482"></a>

## FConcertTakeRecorderManager::OnSessionConnectionChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 100 · prototype

```
void FConcertTakeRecorderManager::OnSessionConnectionChanged(IConcertClientSession &,EConcertConnectionStatus ConnectionStatus)
```

[Разбор связанной реализации](symbols-0889.md#sym-888440)

<a id="sym-888483"></a>

## FConcertTakeRecorderManager::RegisterExtensions

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 103 · prototype

```
void FConcertTakeRecorderManager::RegisterExtensions()
```

[Разбор связанной реализации](symbols-0889.md#sym-888416)

Комментарий исходника

```
~ Widget extension handlers
```

<a id="sym-888484"></a>

## FConcertTakeRecorderManager::UnregisterExtensions

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 104 · prototype

```
void FConcertTakeRecorderManager::UnregisterExtensions()
```

[Разбор связанной реализации](symbols-0889.md#sym-888418)

<a id="sym-888485"></a>

## FConcertTakeRecorderManager::CreateExtensionWidget

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 106 · prototype

```
void FConcertTakeRecorderManager::CreateExtensionWidget(TArray<TSharedRef<class SWidget>> & OutExtensions)
```

[Разбор связанной реализации](symbols-0889.md#sym-888423)

<a id="sym-888486"></a>

## FConcertTakeRecorderManager::CreateRecordButtonOverlay

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 107 · prototype

```
void FConcertTakeRecorderManager::CreateRecordButtonOverlay(TArray<TSharedRef<SWidget>> & OutExtensions)
```

[Разбор связанной реализации](symbols-0889.md#sym-888422)

<a id="sym-888487"></a>

## FConcertTakeRecorderManager::RemoteRecorders

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 109 · prototype

```
SIZE_T FConcertTakeRecorderManager::RemoteRecorders() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888458)

<a id="sym-888488"></a>

## FConcertTakeRecorderManager::ShouldIconBeVisible

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 110 · prototype

```
bool FConcertTakeRecorderManager::ShouldIconBeVisible() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888420)

<a id="sym-888489"></a>

## FConcertTakeRecorderManager::GetMultiUserIconVisibility

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 111 · prototype

```
EVisibility FConcertTakeRecorderManager::GetMultiUserIconVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888421)

<a id="sym-888490"></a>

## FConcertTakeRecorderManager::IsTakeSyncEnabled

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 113 · prototype

```
bool FConcertTakeRecorderManager::IsTakeSyncEnabled() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888444)

<a id="sym-888491"></a>

## FConcertTakeRecorderManager::IsTakeSyncChecked

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 114 · prototype

```
ECheckBoxState FConcertTakeRecorderManager::IsTakeSyncChecked() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888445)

<a id="sym-888492"></a>

## FConcertTakeRecorderManager::HandleTakeSyncCheckBox

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 115 · prototype

```
void FConcertTakeRecorderManager::HandleTakeSyncCheckBox(ECheckBoxState State) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888446)

<a id="sym-888493"></a>

## FConcertTakeRecorderManager::HandleTakeSyncButtonVisibility

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 116 · prototype

```
EVisibility FConcertTakeRecorderManager::HandleTakeSyncButtonVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888447)

<a id="sym-888494"></a>

## FConcertTakeRecorderManager::UpdateSessionClientList

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 118 · prototype

```
void FConcertTakeRecorderManager::UpdateSessionClientList()
```

[Разбор связанной реализации](symbols-0889.md#sym-888452)

<a id="sym-888495"></a>

## FConcertTakeRecorderManager::DisconnectFromSession

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 119 · prototype

```
void FConcertTakeRecorderManager::DisconnectFromSession()
```

[Разбор связанной реализации](symbols-0889.md#sym-888438)

<a id="sym-888496"></a>

## FConcertTakeRecorderManager::ConnectToSession

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 120 · prototype

```
void FConcertTakeRecorderManager::ConnectToSession(IConcertClientSession &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888439)

<a id="sym-888497"></a>

## FConcertTakeRecorderManager::ShouldObjectBeTransacted

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 122 · prototype

```
ETransactionFilterResult FConcertTakeRecorderManager::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs)
```

[Разбор связанной реализации](symbols-0889.md#sym-888457)

<a id="sym-888498"></a>

## FConcertTakeRecorderManager::ShouldPackageBeFiltered

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 123 · prototype

```
EPackageFilterResult FConcertTakeRecorderManager::ShouldPackageBeFiltered(const FConcertPackageInfo & InPackage)
```

[Разбор связанной реализации](symbols-0889.md#sym-888455)

<a id="sym-888499"></a>

## FConcertTakeRecorderManager::CanSkipHotReload

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 124 · prototype

```
bool FConcertTakeRecorderManager::CanSkipHotReload(const FConcertPackageInfo & InPackage)
```

[Разбор связанной реализации](symbols-0889.md#sym-888456)

<a id="sym-888500"></a>

## FConcertTakeRecorderManager::SetupTakeParametersForMultiuser

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 126 · prototype

```
FTakeRecorderParameters FConcertTakeRecorderManager::SetupTakeParametersForMultiuser(const FTakeRecorderParameters & Input)
```

[Разбор связанной реализации](symbols-0889.md#sym-888460)

<a id="sym-888501"></a>

## FConcertTakeRecorderManager::AddReferencedObjects

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 128 · function

```
void FConcertTakeRecorderManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 128–132

```
130 Вызывает Collector.AddReferencedObject(Preset)
131 Вызывает Collector.AddReferencedObject(LastLevelSequence)
```

<a id="sym-888502"></a>

## FConcertTakeRecorderManager::GetReferencerName

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 134 · function

```
FString FConcertTakeRecorderManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FConcertTakeRecorderManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает TEXT("FConcertTakeRecorderManager")
```

<a id="sym-888503"></a>

## FConcertTakeRecorderManager::ReportRecordingError

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 139 · prototype

```
void FConcertTakeRecorderManager::ReportRecordingError(FText &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888441)

<a id="sym-888504"></a>

## FConcertTakeRecorderManager::CanRecord

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 140 · prototype

```
bool FConcertTakeRecorderManager::CanRecord() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888443)

<a id="sym-888505"></a>

## FConcertTakeRecorderManager::CanAnyRecord

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 141 · prototype

```
bool FConcertTakeRecorderManager::CanAnyRecord() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888442)

<a id="sym-888506"></a>

## FConcertTakeRecorderManager::SendInitialState

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 143 · prototype

```
void FConcertTakeRecorderManager::SendInitialState(IConcertClientSession &)
```

[Разбор связанной реализации](symbols-0889.md#sym-888448)

<a id="sym-888507"></a>

## FConcertTakeRecorderManager::OnTakeSyncPropertyChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 144 · prototype

```
void FConcertTakeRecorderManager::OnTakeSyncPropertyChange(bool Value)
```

[Разбор связанной реализации](symbols-0889.md#sym-888434)

<a id="sym-888508"></a>

## FConcertTakeRecorderManager::RecordSettingChange

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 146 · prototype

```
void FConcertTakeRecorderManager::RecordSettingChange(const FConcertClientRecordSetting & RecordSetting)
```

[Разбор связанной реализации](symbols-0889.md#sym-888449)

<a id="sym-888509"></a>

## FConcertTakeRecorderManager::AddRemoteClient

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 147 · prototype

```
void FConcertTakeRecorderManager::AddRemoteClient(const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0889.md#sym-888451)

<a id="sym-888510"></a>

## FConcertTakeRecorderManager::CanReviewLastRecordedSequence

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderManager.h, строка 149 · prototype

```
bool FConcertTakeRecorderManager::CanReviewLastRecordedSequence() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888462)

<a id="sym-888511"></a>

## LLM_DEFINE_TAG

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.cpp, строка 8 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertTakeRecorder)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-888512"></a>

## UE::ConcertTakeRecorder::FConcertTakeRecorderModule::StartupModule

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.cpp, строка 12 · function

```
void UE::ConcertTakeRecorder::FConcertTakeRecorderModule::StartupModule()
```

AST · строки 12–18

```
14 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertTakeRecorder)
16 Вызывает FConcertTakeRecorderStyle::Initialize()
17 Записывает в ConcertManager значение MakeUnique<FConcertTakeRecorderManager>()
```

<a id="sym-888513"></a>

## UE::ConcertTakeRecorder::FConcertTakeRecorderModule::ShutdownModule

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.cpp, строка 20 · function

```
void UE::ConcertTakeRecorder::FConcertTakeRecorderModule::ShutdownModule()
```

AST · строки 20–24

```
22 Вызывает ConcertManager.Reset()
23 Вызывает FConcertTakeRecorderStyle::Shutdown()
```

<a id="sym-888514"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(UE::ConcertTakeRecorder::FConcertTakeRecorderModule,ConcertTakeRecorder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-888515"></a>

## UE::ConcertTakeRecorder::FConcertTakeRecorderModule::Get

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.h, строка 22 · function

```
FConcertTakeRecorderModule & UE::ConcertTakeRecorder::FConcertTakeRecorderModule::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FName ModuleName = "ConcertTakeRecorder";
25 Возвращает FModuleManager::LoadModuleChecked<FConcertTakeRecorderModule>(ModuleName)
```

<a id="sym-888516"></a>

## UE::ConcertTakeRecorder::FConcertTakeRecorderModule::StartupModule

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.h, строка 29 · prototype

```
void UE::ConcertTakeRecorder::FConcertTakeRecorderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0889.md#sym-888512)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-888517"></a>

## UE::ConcertTakeRecorder::FConcertTakeRecorderModule::ShutdownModule

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.h, строка 30 · prototype

```
void UE::ConcertTakeRecorder::FConcertTakeRecorderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0889.md#sym-888513)

<a id="sym-888518"></a>

## UE::ConcertTakeRecorder::FConcertTakeRecorderModule::GetTakeRecorderManager

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderModule.h, строка 33 · function

```
FConcertTakeRecorderManager * UE::ConcertTakeRecorder::FConcertTakeRecorderModule::GetTakeRecorderManager() const
```

Возвращает результат ConcertManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает ConcertManager.Get()
```

<a id="sym-888519"></a>

## FConcertTakeRecorderStyle::InContent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.cpp, строка 13 · function

```
FString FConcertTakeRecorderStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 13–17

```
15 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MultiUserTakes"))->GetContentDir();
16 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-888520"></a>

## FConcertTakeRecorderStyle::GetStyleSetName

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.cpp, строка 21 · function

```
FName FConcertTakeRecorderStyle::GetStyleSetName()
```

AST · строки 21–24

```
23 Возвращает FName(TEXT("ConcertTakeRecorderStyle"))
```

<a id="sym-888521"></a>

## FConcertTakeRecorderStyle::Initialize

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.cpp, строка 26 · function

```
void FConcertTakeRecorderStyle::Initialize()
```

AST · строки 26–51

```
29 Если (StyleSet.IsValid())
31   Завершает вызов без значения
34 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
35 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
36 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
39 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
40 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
41 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
44 Объявляет — const FLinearColor IconColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 0.8f));
47 Вызывает StyleSet->Set("Concert.TakeRecorder.SyncTakes", new IMAGE_PLUGIN_BRUSH("icon_TakeRecorderSync_48x", Icon48x48, IconColorAndOpacity))
48 Вызывает StyleSet->Set("Concert.TakeRecorder.SyncTakes.Small", new IMAGE_PLUGIN_BRUSH("icon_TakeRecorderSync_48x", Icon24x24, IconColorAndOpacity))
49 Вызывает StyleSet->Set("Concert.TakeRecorder.SyncTakes.Tiny", new IMAGE_PLUGIN_BRUSH("icon_TakeRecorderSync_48x", Icon16x16, IconColorAndOpacity))
50 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-888522"></a>

## FConcertTakeRecorderStyle::Shutdown

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.cpp, строка 53 · function

```
void FConcertTakeRecorderStyle::Shutdown()
```

AST · строки 53–61

```
55 Если (StyleSet.IsValid())
57   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
58   Вызывает ensure(StyleSet.IsUnique())
59   Вызывает StyleSet.Reset()
```

<a id="sym-888523"></a>

## FConcertTakeRecorderStyle::Get

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.cpp, строка 63 · function

```
TSharedPtr<class ISlateStyle> FConcertTakeRecorderStyle::Get()
```

AST · строки 63–66

```
65 Возвращает StyleSet
```

<a id="sym-888524"></a>

## FConcertTakeRecorderStyle::Initialize

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.h, строка 10 · prototype

```
void FConcertTakeRecorderStyle::Initialize()
```

[Разбор связанной реализации](symbols-0889.md#sym-888521)

<a id="sym-888525"></a>

## FConcertTakeRecorderStyle::Shutdown

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.h, строка 12 · prototype

```
void FConcertTakeRecorderStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0889.md#sym-888522)

<a id="sym-888526"></a>

## FConcertTakeRecorderStyle::Get

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FConcertTakeRecorderStyle::Get()
```

[Разбор связанной реализации](symbols-0889.md#sym-888523)

<a id="sym-888527"></a>

## FConcertTakeRecorderStyle::GetStyleSetName

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.h, строка 16 · prototype

```
FName FConcertTakeRecorderStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0889.md#sym-888520)

<a id="sym-888528"></a>

## FConcertTakeRecorderStyle::InContent

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderStyle.h, строка 18 · prototype

```
FString FConcertTakeRecorderStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0889.md#sym-888519)

<a id="sym-888529"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSyncPropertyValueChanged,bool)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSyncPropertyValueChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-888530"></a>

## FConcertTakeRecorderSynchronizationCustomization::OpenMultiUserExcludeProperty

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 26 · function

```
void FConcertTakeRecorderSynchronizationCustomization::OpenMultiUserExcludeProperty()
```

AST · строки 26–29

```
28 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Concert Sync")
```

<a id="sym-888531"></a>

## FConcertTakeRecorderSynchronizationCustomization::OnSyncPropertyValueChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 31 · function

```
FOnSyncPropertyValueChanged & FConcertTakeRecorderSynchronizationCustomization::OnSyncPropertyValueChanged()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FOnSyncPropertyValueChanged SyncPropertyChanged;
34 Возвращает SyncPropertyChanged
```

<a id="sym-888532"></a>

## FConcertTakeRecorderSynchronizationCustomization::TakeMetaPropertyChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 37 · function

```
void FConcertTakeRecorderSynchronizationCustomization::TakeMetaPropertyChanged()
```

AST · строки 37–41

```
39 Объявляет — UConcertTakeSynchronization* TakeSync = GetMutableDefault<UConcertTakeSynchronization>();
40 Вызывает TakeSync->SaveConfig()
```

<a id="sym-888533"></a>

## FConcertTakeRecorderSynchronizationCustomization::SyncPropertyChanged

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 43 · function

```
void FConcertTakeRecorderSynchronizationCustomization::SyncPropertyChanged()
```

AST · строки 43–47

```
45 Объявляет — UConcertTakeSynchronization const* TakeSync = GetDefault<UConcertTakeSynchronization>();
46 Вызывает OnSyncPropertyValueChanged().Broadcast(TakeSync->bSyncTakeRecordingTransactions)
```

<a id="sym-888534"></a>

## FConcertTakeRecorderSynchronizationCustomization::CustomizeDetails

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 49 · function

```
void FConcertTakeRecorderSynchronizationCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 49–102

```
52 Объявляет — IDetailCategoryBuilder& TakeSync = DetailLayout.EditCategory("Multi-user Take Synchronization");
54 Объявляет — TSharedPtr<IPropertyHandle> TransactMetaData = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertTakeSynchronization, bTransactTakeMetadata));
56 Вызывает TransactMetaData->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &ThisType::TakeMetaPropertyChanged))
58 Объявляет — TSharedPtr<IPropertyHandle> SyncTakeRecordingProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertTakeSynchronization, bSyncTakeRecordingTransactions));
60 Вызывает SyncTakeRecordingProperty->MarkHiddenByCustomization()
61 Вызывает SyncTakeRecordingProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &ThisType::SyncPropertyChanged))
63 Объявляет — TSharedPtr<SWidget> NameWidget;
64 Объявляет — TSharedPtr<SWidget> ValueWidget;
66 Объявляет — IDetailPropertyRow& SyncDisplayProperty = TakeSync.AddProperty(SyncTakeRecordingProperty);
67 Вызывает SyncDisplayProperty.GetDefaultWidgets(NameWidget,ValueWidget)
68 Объявляет — FDetailWidgetRow& Row = SyncDisplayProperty.CustomWidget(true);
70 Операция — Row.NameContent() [ NameWidget.ToSharedRef() ]
75 Операция — Row.ValueContent() .MinDesiredWidth(250) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(250.f) [ ValueWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .OnNavigate(FSimpleDelegate::CreateLambda([](){OpenMultiUserExcludeProperty();})) .Text((LOCTEXT("SetExclusionFilter","Set Exclusion Filters"))) .ToolTipText(LOCTEXT("SetExclusionFilterToolTip","Click to edit transaction exclusion filter for MultiUser")) ] ]
```

<a id="sym-888535"></a>

## FConcertTakeRecorderSynchronizationCustomization::CustomizeDetails::__anon2c76b8700102

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/ConcertTakeRecorderSynchronizationCustomization.h, строка 96 · function

```
FConcertTakeRecorderSynchronizationCustomization::CustomizeDetails::__anon2c76b8700102()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Вызывает OpenMultiUserExcludeProperty()
```

<a id="sym-888536"></a>

## UMultiUserTakesFunctionLibrary::GetRecordOnClientLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 15 · function

```
bool UMultiUserTakesFunctionLibrary::GetRecordOnClientLocal()
```

AST · строки 15–22

```
17 Объявляет — const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
18 Объявляет — const TSharedPtr<IConcertClientSession> Session = ConcertSyncClient ? ConcertSyncClient->GetConcertClient()->GetCurrentSession() : nullptr;
20 Вызывает UE_CLOGF(!Session, LogConcert, Warning, "MultiUserTakes: Cannot change local RecordOnClient state because this editor is nott in any session!")
21 Возвращает Session && GetRecordOnClient(Session->GetSessionClientEndpointId())
```

<a id="sym-888537"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClientLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 24 · function

```
void UMultiUserTakesFunctionLibrary::SetRecordOnClientLocal(bool bNewValue)
```

AST · строки 24–36

```
26 Объявляет — const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
27 Объявляет — const TSharedPtr<IConcertClientSession> Session = ConcertSyncClient ? ConcertSyncClient->GetConcertClient()->GetCurrentSession() : nullptr;
28 Если (Session)
30   Вызывает SetRecordOnClient(Session->GetSessionClientEndpointId(), bNewValue)
32 Иначе
34   Вызывает UE_LOGF(LogConcert, Warning, "MultiUserTakes: Cannot change local RecordOnClient state because this editor is nott in any session!")
```

<a id="sym-888538"></a>

## UMultiUserTakesFunctionLibrary::GetRecordOnClient

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 38 · function

```
bool UMultiUserTakesFunctionLibrary::GetRecordOnClient(const FGuid & ClientEndpointId)
```

AST · строки 38–48

```
40 Объявляет — using namespace UE::ConcertTakeRecorder;
42 Если (const FConcertTakeRecorderManager* Manager = FConcertTakeRecorderModule::Get().GetTakeRecorderManager())
44   Объявляет — const FConcertClientRecordSetting* Settings = Manager->FindClientRecorderSetting(ClientEndpointId);
45   Возвращает Settings && Settings->Settings.bRecordOnClient
47 Возвращает false
```

<a id="sym-888539"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClient

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 50 · function

```
void UMultiUserTakesFunctionLibrary::SetRecordOnClient(const FGuid & ClientEndpointId,bool bNewValue)
```

AST · строки 50–62

```
52 Объявляет — using namespace UE::ConcertTakeRecorder;
54 Если (FConcertTakeRecorderManager* Manager = FConcertTakeRecorderModule::Get().GetTakeRecorderManager())
56   Объявляет — const bool bClientWasFound = Manager->EditClientSettings( ClientEndpointId, [bNewValue](FTakeRecordSettings& Settings) { Settings.bRecordOnClient = bNewValue; }, { [bNewValue](const FTakeRecordSettings& Settings){ return Settings.bRecordOnClient != bNewValue; } } );
```

<a id="sym-888540"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClient::__anon3fcf3fb40102

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 58 · function

```
UMultiUserTakesFunctionLibrary::SetRecordOnClient::__anon3fcf3fb40102(FTakeRecordSettings& Settings)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [bNewValue]
58 Записывает в Settings.bRecordOnClient значение bNewValue
```

<a id="sym-888541"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClient::__anon3fcf3fb40202

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 59 · function

```
UMultiUserTakesFunctionLibrary::SetRecordOnClient::__anon3fcf3fb40202(FTakeRecordSettings& Settings)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [bNewValue]
59 Возвращает Settings.bRecordOnClient != bNewValue
```

<a id="sym-888542"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClient::__anon3fcf3fb40202::__anon3fcf3fb40302

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 59 · function

```
UMultiUserTakesFunctionLibrary::SetRecordOnClient::__anon3fcf3fb40202::__anon3fcf3fb40302(const FTakeRecordSettings& Settings)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [bNewValue]
59 Возвращает Settings.bRecordOnClient != bNewValue
```

<a id="sym-888543"></a>

## UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 64 · function

```
bool UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal()
```

AST · строки 64–67

```
66 Возвращает GetMutableDefault<UConcertTakeSynchronization>()->bSyncTakeRecordingTransactions
```

<a id="sym-888544"></a>

## UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactions

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 69 · function

```
bool UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactions(const FGuid & ClientEndpointId)
```

AST · строки 69–79

```
71 Объявляет — using namespace UE::ConcertTakeRecorder;
73 Если (const FConcertTakeRecorderManager* Manager = FConcertTakeRecorderModule::Get().GetTakeRecorderManager())
75   Объявляет — const FConcertClientRecordSetting* Settings = Manager->FindClientRecorderSetting(ClientEndpointId);
76   Возвращает Settings && Settings->bTakeSyncEnabled
78 Возвращает false
```

<a id="sym-888545"></a>

## UMultiUserTakesFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Private/MultiUserTakesFunctionLibrary.cpp, строка 81 · function

```
void UMultiUserTakesFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal(bool bNewValue)
```

AST · строки 81–91

```
83 Объявляет — UConcertTakeSynchronization* Settings = GetMutableDefault<UConcertTakeSynchronization>();
84 Если (Settings->bSyncTakeRecordingTransactions != bNewValue)
86   Записывает в Settings->bSyncTakeRecordingTransactions значение bNewValue
89   Вызывает FConcertTakeRecorderSynchronizationCustomization::OnSyncPropertyValueChanged().Broadcast(bNewValue)
```

<a id="sym-888546"></a>

## UMultiUserTakesFunctionLibrary::GetRecordOnClientLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 20 · prototype

```
bool UMultiUserTakesFunctionLibrary::GetRecordOnClientLocal()
```

[Разбор связанной реализации](symbols-0889.md#sym-888536)

Комментарий исходника

```
Gets the checkbox value in the "Record On Client" column in the settings displayed at the bottom of the "Take Recorder" tab.
This is an utility for getting the local client's value; GetRecordOnClient can also be used.
```

<a id="sym-888547"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClientLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 27 · prototype

```
void UMultiUserTakesFunctionLibrary::SetRecordOnClientLocal(bool bNewValue)
```

[Разбор связанной реализации](symbols-0889.md#sym-888537)

Комментарий исходника

```
Sets the checkbox value in the "Record On Client" column in the settings displayed at the bottom of the "Take Recorder" tab.
This is an utility for setting the local client's value; SetRecordOnClient can also be used.
```

<a id="sym-888548"></a>

## UMultiUserTakesFunctionLibrary::GetRecordOnClient

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 36 · prototype

```
bool UMultiUserTakesFunctionLibrary::GetRecordOnClient(const FGuid & ClientEndpointId)
```

[Разбор связанной реализации](symbols-0889.md#sym-888538)

Комментарий исходника

```
Gets the checkbox value in the "Record On Client" column in the settings displayed at the bottom of the "Take Recorder" tab.
This function queries the state of any connected client. For the local client, you can also use GetRecordOnClientLocal.

@param ClientEndpointId ID of the client. You can get this by using e.g.UMultiUserSubsystem::GetRemoteClientIds or UMultiUserSubsystem::GetLocalClientId.
```

<a id="sym-888549"></a>

## UMultiUserTakesFunctionLibrary::SetRecordOnClient

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 46 · prototype

```
void UMultiUserTakesFunctionLibrary::SetRecordOnClient(const FGuid & ClientEndpointId,bool bNewValue)
```

[Разбор связанной реализации](symbols-0889.md#sym-888539)

Комментарий исходника

```
Sets the checkbox value in the "Record On Client" column in the settings displayed at the bottom of the "Take Recorder" tab.
This function queries the state of any connected client. For the local client, you can also use SetRecordOnClientLocal.

@param ClientEndpointId ID of the client. You can get this by using e.g.UMultiUserSubsystem::GetRemoteClientIds or UMultiUserSubsystem::GetLocalClientId.
@param bNewValue The new value to set
```

<a id="sym-888550"></a>

## UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 53 · prototype

```
bool UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactionsLocal()
```

[Разбор связанной реализации](symbols-0889.md#sym-888543)

Комментарий исходника

```
Gets the value of the "SynchronizeTakeRecorderTransactions" checkbox in the settings displayed at the bottom of the "Take Recorder" tab.
This is an utility for getting the local client's value; GetSynchronizeTakeRecorderTransactions can also be used.
```

<a id="sym-888551"></a>

## UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactions

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 62 · prototype

```
bool UMultiUserTakesFunctionLibrary::GetSynchronizeTakeRecorderTransactions(const FGuid & ClientEndpointId)
```

[Разбор связанной реализации](symbols-0889.md#sym-888544)

Комментарий исходника

```
Gets the value of the "SynchronizeTakeRecorderTransactions" checkbox in the settings displayed at the bottom of the "Take Recorder" tab.
This function queries the state of any connected client. For the local client, you can also use GetSynchronizeTakeRecorderTransactionsLocal.

@param ClientEndpointId ID of the client. You can get this by using e.g.UMultiUserSubsystem::GetRemoteClientIds or UMultiUserSubsystem::GetLocalClientId.
```

<a id="sym-888552"></a>

## UMultiUserTakesFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/Public/MultiUserTakesFunctionLibrary.h, строка 69 · prototype

```
void UMultiUserTakesFunctionLibrary::SetSynchronizeTakeRecorderTransactionsLocal(bool bNewValue)
```

[Разбор связанной реализации](symbols-0889.md#sym-888545)

Комментарий исходника

```
Sets the value of the "SynchronizeTakeRecorderTransactions" checkbox in the settings displayed at the bottom of the "Take Recorder" tab.
@note Only the value of the local client can be set. Setting of remote clients is not implemented (no technical reason - there just never was a use-case).
```

<a id="sym-888553"></a>

## FOperatorStackEditorBodyBuilder::SetCustomWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 6 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetCustomWidget(TSharedPtr<SWidget> InWidget)
```

Границы Ctags · строки 6–10

```
8 Записывает в CustomWidget значение InWidget
9 Возвращает *this
```

<a id="sym-888554"></a>

## FOperatorStackEditorBodyBuilder::SetShowDetailsView

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 12 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetShowDetailsView(bool bInShowDetailsView)
```

Границы Ctags · строки 12–16

```
14 Записывает в bShowDetailsView значение bInShowDetailsView
15 Возвращает *this
```

<a id="sym-888555"></a>

## FOperatorStackEditorBodyBuilder::SetDetailsViewItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 18 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetDetailsViewItem(TSharedPtr<FOperatorStackEditorItem> InItem)
```

Границы Ctags · строки 18–22

```
20 Записывает в DetailsViewItem значение InItem
21 Возвращает *this
```

<a id="sym-888556"></a>

## FOperatorStackEditorBodyBuilder::DisallowProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 24 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::DisallowProperty(FProperty * InProperty)
```

Границы Ctags · строки 24–28

```
26 Вызывает DisallowedDetailsViewItems.Add(MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakePropertyId(InProperty)))
27 Возвращает *this
```

<a id="sym-888557"></a>

## FOperatorStackEditorBodyBuilder::DisallowCategory

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 30 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::DisallowCategory(const FName & InCategory)
```

Границы Ctags · строки 30–34

```
32 Вызывает DisallowedDetailsViewItems.Add(MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakeCategoryId(InCategory)))
33 Возвращает *this
```

<a id="sym-888558"></a>

## FOperatorStackEditorBodyBuilder::AllowProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 36 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::AllowProperty(FProperty * InProperty)
```

Границы Ctags · строки 36–40

```
38 Вызывает AllowedDetailsViewItems.Add(MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakePropertyId(InProperty)))
39 Возвращает *this
```

<a id="sym-888559"></a>

## FOperatorStackEditorBodyBuilder::AllowCategory

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 42 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::AllowCategory(const FName & InCategory)
```

Границы Ctags · строки 42–46

```
44 Вызывает AllowedDetailsViewItems.Add(MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakeCategoryId(InCategory)))
45 Возвращает *this
```

<a id="sym-888560"></a>

## FOperatorStackEditorBodyBuilder::ExpandProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 48 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::ExpandProperty(FProperty * InProperty)
```

Границы Ctags · строки 48–52

```
50 Вызывает ExpandedDetailsViewItems.Add(MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakePropertyId(InProperty)))
51 Возвращает *this
```

<a id="sym-888561"></a>

## FOperatorStackEditorBodyBuilder::CollapseProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 54 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::CollapseProperty(FProperty * InProperty)
```

Границы Ctags · строки 54–58

```
56 Вызывает CollapsedDetailsViewItems.Add(MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakePropertyId(InProperty)))
57 Возвращает *this
```

<a id="sym-888562"></a>

## FOperatorStackEditorBodyBuilder::SetEmptyBodyText

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorBodyBuilder.cpp, строка 60 · function

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetEmptyBodyText(const FText & InText)
```

Границы Ctags · строки 60–64

```
62 Записывает в EmptyBodyText значение InText
63 Возвращает *this
```

<a id="sym-888563"></a>

## FOperatorStackEditorHeaderBuilder::SetIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 7 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetIcon(const FSlateBrush * InIcon)
```

Границы Ctags · строки 7–11

```
9 Записывает в Icon значение InIcon
10 Возвращает *this
```

<a id="sym-888564"></a>

## FOperatorStackEditorHeaderBuilder::SetLabel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 13 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetLabel(const FText & InLabel)
```

Границы Ctags · строки 13–17

```
15 Записывает в Label значение InLabel
16 Возвращает *this
```

<a id="sym-888565"></a>

## FOperatorStackEditorHeaderBuilder::SetTooltip

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 19 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetTooltip(const FText & InTooltip)
```

Границы Ctags · строки 19–23

```
21 Записывает в Tooltip значение InTooltip
22 Возвращает *this
```

<a id="sym-888566"></a>

## FOperatorStackEditorHeaderBuilder::SetBorderColor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 25 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetBorderColor(const FLinearColor & InColor)
```

Границы Ctags · строки 25–29

```
27 Записывает в BorderColor значение InColor
28 Возвращает *this
```

<a id="sym-888567"></a>

## FOperatorStackEditorHeaderBuilder::SetStartsExpanded

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 31 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetStartsExpanded(bool bInExpanded)
```

Границы Ctags · строки 31–35

```
33 Записывает в bStartsExpanded значение bInExpanded
34 Возвращает *this
```

<a id="sym-888568"></a>

## FOperatorStackEditorHeaderBuilder::SetDraggable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 37 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetDraggable(bool bInDraggable)
```

Границы Ctags · строки 37–41

```
39 Записывает в bDraggable значение bInDraggable
40 Возвращает *this
```

<a id="sym-888569"></a>

## FOperatorStackEditorHeaderBuilder::SetCommandList

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 43 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetCommandList(TSharedPtr<FUICommandList> InCommands)
```

Границы Ctags · строки 43–47

```
45 Записывает в CommandList значение InCommands
46 Возвращает *this
```

<a id="sym-888570"></a>

## FOperatorStackEditorHeaderBuilder::SetContextMenu

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 49 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetContextMenu(const FName & InToolMenuName)
```

Границы Ctags · строки 49–53

```
51 Записывает в ContextMenuName значение InToolMenuName
52 Возвращает *this
```

<a id="sym-888571"></a>

## FOperatorStackEditorHeaderBuilder::SetCustomWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 55 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetCustomWidget(TSharedPtr<SWidget> InWidget)
```

Границы Ctags · строки 55–59

```
57 Записывает в CustomWidget значение InWidget
58 Возвращает *this
```

<a id="sym-888572"></a>

## FOperatorStackEditorHeaderBuilder::SetMessageBox

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 61 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetMessageBox(const TAttribute<EOperatorStackEditorMessageType> & InType,const TAttribute<FText> & InText)
```

Границы Ctags · строки 61–66

```
63 Записывает в MessageBoxType значение InType
64 Записывает в MessageBoxText значение InText
65 Возвращает *this
```

<a id="sym-888573"></a>

## FOperatorStackEditorHeaderBuilder::SetProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 68 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetProperty(FProperty * InProperty)
```

Границы Ctags · строки 68–72

```
70 Записывает в Property значение MakeShared<FCustomDetailsViewItemId>(FCustomDetailsViewItemId::MakePropertyId(InProperty))
71 Возвращает *this
```

<a id="sym-888574"></a>

## FOperatorStackEditorHeaderBuilder::SetToolbarMenu

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 74 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetToolbarMenu(const FName & InActionMenuName)
```

Границы Ctags · строки 74–78

```
76 Записывает в ToolbarMenuName значение InActionMenuName
77 Возвращает *this
```

<a id="sym-888575"></a>

## FOperatorStackEditorHeaderBuilder::SetToolMenu

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 80 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetToolMenu(const FName & InToolMenuName,const FText & InToolMenuLabel,const FSlateBrush * InToolMenuIcon)
```

Границы Ctags · строки 80–86

```
82 Записывает в ToolMenuName значение InToolMenuName
83 Записывает в ToolMenuLabel значение InToolMenuLabel
84 Записывает в ToolMenuIcon значение InToolMenuIcon
85 Возвращает *this
```

<a id="sym-888576"></a>

## FOperatorStackEditorHeaderBuilder::SetSearchAllowed

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 88 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetSearchAllowed(bool bInSearchable)
```

Границы Ctags · строки 88–92

```
90 Записывает в bSearchAllowed значение bInSearchable
91 Возвращает *this
```

<a id="sym-888577"></a>

## FOperatorStackEditorHeaderBuilder::SetSearchKeywords

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 94 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetSearchKeywords(const TSet<FString> & InKeywords)
```

Границы Ctags · строки 94–98

```
96 Записывает в SearchKeywords значение InKeywords
97 Возвращает *this
```

<a id="sym-888578"></a>

## FOperatorStackEditorHeaderBuilder::SetSearchPinnedKeywords

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 100 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetSearchPinnedKeywords(const TSet<FString> & InKeywords)
```

Границы Ctags · строки 100–104

```
102 Записывает в SearchPinnedKeywords значение InKeywords
103 Возвращает *this
```

<a id="sym-888579"></a>

## FOperatorStackEditorHeaderBuilder::SetExpandable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Builders/OperatorStackEditorHeaderBuilder.cpp, строка 106 · function

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetExpandable(bool bInExpandable)
```

Границы Ctags · строки 106–110

```
108 Записывает в bExpandable значение bInExpandable
109 Возвращает *this
```

<a id="sym-888580"></a>

## UOperatorStackEditorStackCustomization::RegisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 7 · function

```
bool UOperatorStackEditorStackCustomization::RegisterCustomizationFor(const UStruct * InItemDefinition)
```

AST · строки 7–12

```
9 Объявляет — bool bAlreadyInSet = false;
10 Вызывает SupportedDefinitions.Add(InItemDefinition, &bAlreadyInSet)
11 Возвращает !bAlreadyInSet
```

<a id="sym-888581"></a>

## UOperatorStackEditorStackCustomization::RegisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 14 · function

```
bool UOperatorStackEditorStackCustomization::RegisterCustomizationFor(const FFieldClass * InItemDefinition)
```

AST · строки 14–19

```
16 Объявляет — bool bAlreadyInSet = false;
17 Вызывает SupportedFieldClasses.Add(InItemDefinition, &bAlreadyInSet)
18 Возвращает !bAlreadyInSet
```

<a id="sym-888582"></a>

## UOperatorStackEditorStackCustomization::UnregisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 21 · function

```
bool UOperatorStackEditorStackCustomization::UnregisterCustomizationFor(const UStruct * InItemDefinition)
```

AST · строки 21–24

```
23 Возвращает SupportedDefinitions.Remove(InItemDefinition) > 0
```

<a id="sym-888583"></a>

## UOperatorStackEditorStackCustomization::UnregisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 26 · function

```
bool UOperatorStackEditorStackCustomization::UnregisterCustomizationFor(const FFieldClass * InItemDefinition)
```

AST · строки 26–29

```
28 Возвращает SupportedFieldClasses.Remove(InItemDefinition) > 0
```

<a id="sym-888584"></a>

## UOperatorStackEditorStackCustomization::IsCustomizationSupportedFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 31 · function

```
bool UOperatorStackEditorStackCustomization::IsCustomizationSupportedFor(const FOperatorStackEditorItemPtr & InItem) const
```

AST · строки 31–71

```
33 Если (!InItem.IsValid())
35   Возвращает false
38 Если (const UStruct* ItemStruct = InItem->GetValueType().Get<UStruct>())
40   Если (SupportedDefinitions.Contains(ItemStruct))
42     Возвращает true
45   Перебор — for (const TObjectPtr<const UStruct>& SupportedDefinition : SupportedDefinitions)
47     Если (ItemStruct->IsChildOf(SupportedDefinition.Get()))
49       Возвращает true
54 Если (const FFieldClass* ItemClass = InItem->GetValueType().Get<FFieldClass>())
56   Если (SupportedFieldClasses.Contains(ItemClass))
58     Возвращает true
61   Перебор — for (const FFieldClass* SupportedFieldClass : SupportedFieldClasses)
63     Если (ItemClass->IsChildOf(SupportedFieldClass))
65       Возвращает true
70 Возвращает false
```

<a id="sym-888585"></a>

## UOperatorStackEditorStackCustomization::GetIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 73 · function

```
const FSlateBrush * UOperatorStackEditorStackCustomization::GetIcon() const
```

AST · строки 73–76

```
75 Возвращает FSlateIconFinder::FindIconBrushForClass(GetClass())
```

<a id="sym-888586"></a>

## UOperatorStackEditorStackCustomization::RefreshActiveSelection

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 78 · function

```
void UOperatorStackEditorStackCustomization::RefreshActiveSelection(UObject * InContext,bool bInForce) const
```

AST · строки 78–93

```
80 Если (!IsValid(InContext))
82   Завершает вызов без значения
85 Объявляет — UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get();
87 Если (!Subsystem)
89   Завершает вызов без значения
92 Вызывает Subsystem->RefreshCustomizationWidget(InContext, bInForce)
```

<a id="sym-888587"></a>

## UOperatorStackEditorStackCustomization::FocusCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Customizations/OperatorStackEditorStackCustomization.cpp, строка 95 · function

```
void UOperatorStackEditorStackCustomization::FocusCustomization(const UObject * InContext) const
```

AST · строки 95–109

```
97 Если (!IsValid(InContext))
99   Завершает вызов без значения
102 Объявляет — UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get();
103 Если (!Subsystem)
105   Завершает вызов без значения
108 Вызывает Subsystem->FocusCustomizationWidget(InContext, Identifier)
```

<a id="sym-888588"></a>

## FOperatorStackEditorTree::FOperatorStackEditorTreeNode::FOperatorStackEditorTreeNode

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 7 · function

```
FOperatorStackEditorTree::FOperatorStackEditorTreeNode::FOperatorStackEditorTreeNode(int32 InItemIndex,int32 InParentIndex)
```

Границы Ctags с фрагментами · строки 7–13

```
9 Обновляет check(InItemIndex >= 0) операцией ItemIndex = с InItemIndex
12 Записывает в ParentIndex значение InParentIndex
```

<a id="sym-888589"></a>

## FOperatorStackEditorTree::FOperatorStackEditorTree

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 15 · function

```
FOperatorStackEditorTree::FOperatorStackEditorTree(UOperatorStackEditorStackCustomization * InCustomization,FOperatorStackEditorContextPtr InContext)
```

AST с фрагментами · строки 15–34

```
16 Инициализирует — : CustomizationWeak(InCustomization)
18 Вызывает check(InCustomization && InContext.IsValid())
20 Записывает в ContextWeak значение InContext
23 Объявляет — TSharedPtr<FOperatorStackEditorItem> RootItem;
24 Если (InCustomization->GetRootItem(*InContext.Get(), RootItem) && RootItem.IsValid() && RootItem->HasValue())
28   Вызывает check(InCustomization->IsCustomizationSupportedFor(RootItem)) Items.Empty(1)
32   Вызывает BuildTreeInternal({RootItem}, INDEX_NONE)
```

<a id="sym-888590"></a>

## FOperatorStackEditorTree::GetRootItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 36 · function

```
FOperatorStackEditorItemPtr FOperatorStackEditorTree::GetRootItem() const
```

AST · строки 36–44

```
38 Если (RootNode.IsValid() && Items.IsValidIndex(RootNode->ItemIndex))
40   Возвращает Items[RootNode->ItemIndex]
43 Возвращает nullptr
```

<a id="sym-888591"></a>

## FOperatorStackEditorTree::GetChildrenItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 46 · function

```
TArray<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetChildrenItems(FOperatorStackEditorItemPtr InItem) const
```

AST с фрагментами · строки 46–65

```
48 Объявляет — TArray<FOperatorStackEditorItemPtr> Children;
50 Объявляет — const int32 Index = Items.Find(InItem);
52 Если (Nodes.IsValidIndex(Index))
54   Вызывает Children.Reserve(Nodes[Index]->ChildrenIndices.Num())
56   Перебор — for (const int32 ChildIndex : Nodes[Index]->ChildrenIndices)
58     Вызывает check(Items.IsValidIndex(ChildIndex)) Children.Add(Items[ChildIndex])
64 Возвращает Children
```

<a id="sym-888592"></a>

## FOperatorStackEditorTree::GetParentItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 67 · function

```
FOperatorStackEditorItemPtr FOperatorStackEditorTree::GetParentItem(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 67–82

```
69 Объявляет — const int32 Index = Items.Find(InItem);
71 Если (Nodes.IsValidIndex(Index))
73   Объявляет — const int32 ParentIndex = Nodes[Index]->ParentIndex;
75   Если (Items.IsValidIndex(ParentIndex))
77     Возвращает Items[Nodes[Index]->ParentIndex]
81 Возвращает nullptr
```

<a id="sym-888593"></a>

## FOperatorStackEditorTree::GetLeafItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 84 · function

```
TArray<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetLeafItems() const
```

AST с фрагментами · строки 84–99

```
86 Объявляет — TArray<FOperatorStackEditorItemPtr> LeafItems;
88 Перебор — for (const FOperatorStackEditorTreeNodePtr& Node : Nodes)
90   Если (Node->ChildrenIndices.IsEmpty())
92     Вызывает check(Items.IsValidIndex(Node->ItemIndex)) LeafItems.Add(Items[Node->ItemIndex])
98 Возвращает LeafItems
```

<a id="sym-888594"></a>

## FOperatorStackEditorTree::GetAllItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 101 · function

```
TConstArrayView<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetAllItems() const
```

AST · строки 101–104

```
103 Возвращает Items
```

<a id="sym-888595"></a>

## FOperatorStackEditorTree::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 106 · function

```
const FOperatorStackEditorContext & FOperatorStackEditorTree::GetContext() const
```

Границы Ctags с фрагментами · строки 106–111

```
108 Объявляет — const FOperatorStackEditorContextPtr Context = ContextWeak.Pin();
109 Операция — check(Context.IsValid()) return *Context
```

<a id="sym-888596"></a>

## FOperatorStackEditorTree::GetCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 113 · function

```
UOperatorStackEditorStackCustomization * FOperatorStackEditorTree::GetCustomization() const
```

Возвращает результат CustomizationWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает CustomizationWeak.Get()
```

<a id="sym-888597"></a>

## FOperatorStackEditorTree::Contains

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 118 · function

```
bool FOperatorStackEditorTree::Contains(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 118–134

```
120 Если (!InItem.IsValid())
122   Возвращает false
125 Возвращает Items.ContainsByPredicate([InItem](FOperatorStackEditorItemPtr InTreeItem) { if (InTreeItem.IsValid()) { return *InTreeItem.Get() == *InItem.Get(); } return false; })
```

<a id="sym-888598"></a>

## FOperatorStackEditorTree::Contains::__anon1286c65a0102

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 126 · function

```
FOperatorStackEditorTree::Contains::__anon1286c65a0102(FOperatorStackEditorItemPtr InTreeItem)
```

Лямбда AST · строки 126–133

```
125 Захват лямбды — [InItem]
127 Если (InTreeItem.IsValid())
129   Возвращает *InTreeItem.Get() == *InItem.Get()
132 Возвращает false
```

<a id="sym-888599"></a>

## FOperatorStackEditorTree::GetSupportedChildrenItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 136 · function

```
TArray<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetSupportedChildrenItems(const FOperatorStackEditorItemPtr & InParentItem) const
```

AST · строки 136–154

```
138 Объявляет — TArray<FOperatorStackEditorItemPtr> ChildrenPtr;
140 Если (!InParentItem.IsValid() || !InParentItem->HasValue())
142   Возвращает ChildrenPtr
145 Объявляет — const UOperatorStackEditorStackCustomization* StackCustomization = CustomizationWeak.Get();
146 Вызывает StackCustomization->GetChildrenItem(InParentItem, ChildrenPtr)
148 Вызывает ChildrenPtr.RemoveAll([StackCustomization](const FOperatorStackEditorItemPtr& InItem) { return !InItem.IsValid() || !InItem->HasValue() || !StackCustomization->IsCustomizationSupportedFor(InItem); })
153 Возвращает ChildrenPtr
```

<a id="sym-888600"></a>

## FOperatorStackEditorTree::GetSupportedChildrenItems::__anon1286c65a0202

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 149 · function

```
FOperatorStackEditorTree::GetSupportedChildrenItems::__anon1286c65a0202(const FOperatorStackEditorItemPtr& InItem)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [StackCustomization]
150 Возвращает !InItem.IsValid() || !InItem->HasValue() || !StackCustomization->IsCustomizationSupportedFor(InItem)
```

<a id="sym-888601"></a>

## FOperatorStackEditorTree::BuildTreeInternal

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Items/OperatorStackEditorTree.cpp, строка 156 · function

```
void FOperatorStackEditorTree::BuildTreeInternal(const TArray<FOperatorStackEditorItemPtr> & InSupportedItems,int32 InParentIndex)
```

AST с фрагментами · строки 156–187

```
158 Перебор — for (const FOperatorStackEditorItemPtr& SupportedItem : InSupportedItems)
161   Если (!SupportedItem.IsValid() || !SupportedItem->HasValue() || Contains(SupportedItem))
165     Переходит к следующей итерации — continue;
168   Объявляет — const int32 ItemIndex = Items.Add(SupportedItem);
170   Объявляет — FOperatorStackEditorTreeNodePtr Node = MakeShared<FOperatorStackEditorTreeNode>(ItemIndex, InParentIndex);
171   Вызывает Nodes.Add(Node)
173   Если (InParentIndex == INDEX_NONE)
175     Обновляет check(!RootNode.IsValid()) операцией RootNode = с Node
178   Иначе
180     Вызывает check(Nodes.IsValidIndex(InParentIndex)) Nodes[InParentIndex]->ChildrenIndices.AddUnique(ItemIndex)
185   Вызывает BuildTreeInternal(GetSupportedChildrenItems(SupportedItem), ItemIndex)
```

<a id="sym-888602"></a>

## FOperatorStackEditorStyle::FOperatorStackEditorStyle

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Styles/OperatorStackEditorStyle.cpp, строка 9 · function

```
FOperatorStackEditorStyle::FOperatorStackEditorStyle()
```

AST · строки 9–25

```
10 Инициализирует — : FSlateStyleSet(TEXT("OperatorStackEditor"))
12 Объявляет — const FLinearColor BackgroundColor = COLOR("#1A1A1AFF");
14 Вызывает Set("HoverColor", COLOR("#808080FF"))
15 Вызывает Set("PropertiesBackgroundColor", COLOR("#1A1A1AFF"))
16 Вызывает Set("BackgroundColor", BackgroundColor)
17 Вызывает Set("ForegroundColor", COLOR("#242424FF"))
19 Объявляет — const FTableViewStyle DefaultTreeViewStyle = FTableViewStyle() .SetBackgroundBrush(FSlateColorBrush(BackgroundColor));
22 Вызывает Set("ListViewStyle", DefaultTreeViewStyle)
24 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-888603"></a>

## FOperatorStackEditorStyle::~FOperatorStackEditorStyle

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Styles/OperatorStackEditorStyle.cpp, строка 27 · function

```
FOperatorStackEditorStyle::~FOperatorStackEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-888604"></a>

## FOperatorStackEditorStyle::FOperatorStackEditorStyle

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Styles/OperatorStackEditorStyle.h, строка 10 · prototype

```
FOperatorStackEditorStyle::FOperatorStackEditorStyle()
```

[Разбор связанной реализации](symbols-0889.md#sym-888602)

<a id="sym-888605"></a>

## FOperatorStackEditorStyle::Get

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Styles/OperatorStackEditorStyle.h, строка 14 · function

```
FOperatorStackEditorStyle & FOperatorStackEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FOperatorStackEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-888606"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOperatorStackEditorSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-888607"></a>

## UOperatorStackEditorSubsystem::Get

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 19 · function

```
UOperatorStackEditorSubsystem * UOperatorStackEditorSubsystem::Get()
```

AST · строки 19–26

```
21 Если (GEditor)
23   Возвращает GEditor->GetEditorSubsystem<UOperatorStackEditorSubsystem>()
25 Возвращает nullptr
```

<a id="sym-888608"></a>

## UOperatorStackEditorSubsystem::Initialize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 28 · function

```
void UOperatorStackEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 28–36

```
30 Вызывает Super::Initialize(Collection)
32 Вызывает ScanForStackCustomizations()
34 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
35 Вызывает LevelEditorModule.OnLevelEditorCreated().AddUObject(this, &UOperatorStackEditorSubsystem::OnLevelEditorCreated)
```

<a id="sym-888609"></a>

## UOperatorStackEditorSubsystem::Deinitialize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 38 · function

```
void UOperatorStackEditorSubsystem::Deinitialize()
```

AST · строки 38–50

```
40 Вызывает Super::Deinitialize()
42 Вызывает CustomizationStacks.Empty()
43 Вызывает CustomizationWidgets.Empty()
44 Вызывает TabInstances.Empty()
46 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
48   Вызывает LevelEditorModule->OnLevelEditorCreated().RemoveAll(this)
```

<a id="sym-888610"></a>

## UOperatorStackEditorSubsystem::RegisterStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 52 · function

```
bool UOperatorStackEditorSubsystem::RegisterStackCustomization(const TSubclassOf<UOperatorStackEditorStackCustomization> InStackCustomizationClass)
```

AST · строки 52–78

```
54 Если (!InStackCustomizationClass->IsChildOf(UOperatorStackEditorStackCustomization::StaticClass()) || InStackCustomizationClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
57   Возвращает false
60 Объявляет — UOperatorStackEditorStackCustomization* StackCustomization = InStackCustomizationClass->GetDefaultObject<UOperatorStackEditorStackCustomization>();
61 Если (!StackCustomization)
63   Возвращает false
66 Объявляет — const FName StackIdentifier = StackCustomization->GetIdentifier();
68 Если (CustomizationStacks.Contains(StackIdentifier))
70   Возвращает false
73 Вызывает CustomizationStacks.Add(StackIdentifier, StackCustomization)
75 Вызывает UE_LOGF(LogOperatorStackEditorSubsystem, Display, "OperatorStack customization registered : Class %ls - Identifier %ls", *InStackCustomizationClass->GetName(), *StackIdentifier.ToString())
77 Возвращает true
```

<a id="sym-888611"></a>

## UOperatorStackEditorSubsystem::UnregisterStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 80 · function

```
bool UOperatorStackEditorSubsystem::UnregisterStackCustomization(const TSubclassOf<UOperatorStackEditorStackCustomization> InStackCustomizationClass)
```

AST · строки 80–100

```
82 Объявляет — const UOperatorStackEditorStackCustomization* StackCustomization = InStackCustomizationClass->GetDefaultObject<UOperatorStackEditorStackCustomization>();
83 Если (!StackCustomization)
85   Возвращает false
88 Объявляет — const FName StackIdentifier = StackCustomization->GetIdentifier();
90 Если (!CustomizationStacks.Contains(StackIdentifier))
92   Возвращает false
95 Вызывает CustomizationStacks.Remove(StackIdentifier)
97 Вызывает UE_LOGF(LogOperatorStackEditorSubsystem, Display, "OperatorStack customization unregistered : Class %ls - Identifier %ls", *InStackCustomizationClass->GetName(), *StackIdentifier.ToString())
99 Возвращает true
```

<a id="sym-888612"></a>

## UOperatorStackEditorSubsystem::GenerateWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 102 · function

```
TSharedRef<SOperatorStackEditorWidget> UOperatorStackEditorSubsystem::GenerateWidget()
```

AST · строки 102–117

```
105 Объявляет — int32 NewId = 0;
106 Цикл с условием — while (CustomizationWidgets.Contains(NewId))
108   Операция — NewId++
111 Объявляет — TSharedRef<SOperatorStackEditorWidget> NewWidget = SNew(SOperatorStackEditorPanel) .PanelId(NewId);
114 Вызывает CustomizationWidgets.Add(NewId, NewWidget)
116 Возвращает NewWidget
```

<a id="sym-888613"></a>

## UOperatorStackEditorSubsystem::FindWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 119 · function

```
TSharedPtr<SOperatorStackEditorWidget> UOperatorStackEditorSubsystem::FindWidget(int32 InId)
```

AST · строки 119–127

```
121 Если (const TWeakPtr<SOperatorStackEditorWidget>* WidgetWeak = CustomizationWidgets.Find(InId))
123   Возвращает WidgetWeak->Pin()
126 Возвращает nullptr
```

<a id="sym-888614"></a>

## UOperatorStackEditorSubsystem::FindWidgets

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 129 · function

```
TArray<TSharedPtr<SOperatorStackEditorWidget>> UOperatorStackEditorSubsystem::FindWidgets(const UWorld * InContext)
```

AST · строки 129–157

```
131 Объявляет — TArray<TSharedPtr<SOperatorStackEditorWidget>> Widgets;
132 Вызывает Widgets.Reserve(TabInstances.Num())
134 Если (IsValid(InContext))
136   Перебор — for (TSharedPtr<FOperatorStackEditorTabInstance>& TabInstance : TabInstances)
138     Если (!TabInstance.IsValid())
140       Переходит к следующей итерации — continue;
143     Объявляет — TSharedPtr<ILevelEditor> LevelEditor = TabInstance->GetLevelEditor();
144     Если (!LevelEditor.IsValid())
146       Переходит к следующей итерации — continue;
149     Если (LevelEditor->GetWorld() == InContext)
151       Вызывает Widgets.Emplace(TabInstance->GetOperatorStackEditorWidget())
156 Возвращает Widgets
```

<a id="sym-888615"></a>

## UOperatorStackEditorSubsystem::ForEachCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 159 · function

```
bool UOperatorStackEditorSubsystem::ForEachCustomization(TFunctionRef<bool (UOperatorStackEditorStackCustomization *)> InFunction) const
```

AST · строки 159–185

```
161 Объявляет — TArray<UOperatorStackEditorStackCustomization*> Customizations;
163 Перебор — for (const TPair<FName, TObjectPtr<UOperatorStackEditorStackCustomization>>& CustomizationPair : CustomizationStacks)
165   Если (IsValid(CustomizationPair.Value))
167     Вызывает Customizations.Add(CustomizationPair.Value)
171 Вызывает Customizations.Sort([](const UOperatorStackEditorStackCustomization& InA, const UOperatorStackEditorStackCustomization& InB) { return InA.GetPriority() > InB.GetPriority(); })
176 Перебор — for (UOperatorStackEditorStackCustomization* Customization : Customizations)
178   Если (!InFunction(Customization))
180     Возвращает false
184 Возвращает true
```

<a id="sym-888616"></a>

## UOperatorStackEditorSubsystem::ForEachCustomization::__anonc2f703b90102

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 172 · function

```
UOperatorStackEditorSubsystem::ForEachCustomization::__anonc2f703b90102(const UOperatorStackEditorStackCustomization& InA, const UOperatorStackEditorStackCustomization& InB)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — []
173 Возвращает InA.GetPriority() > InB.GetPriority()
```

<a id="sym-888617"></a>

## UOperatorStackEditorSubsystem::ForEachCustomizationWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 187 · function

```
bool UOperatorStackEditorSubsystem::ForEachCustomizationWidget(TFunctionRef<bool (TSharedRef<SOperatorStackEditorWidget>)> InFunction) const
```

AST · строки 187–206

```
189 Объявляет — TArray<TWeakPtr<SOperatorStackEditorWidget>> WeakWidgets;
190 Вызывает CustomizationWidgets.GenerateValueArray(WeakWidgets)
192 Перебор — for (TWeakPtr<SOperatorStackEditorWidget>& WeakWidget : WeakWidgets)
194   Объявляет — TSharedPtr<SOperatorStackEditorWidget> Widget = WeakWidget.Pin();
196   Если (Widget.IsValid())
198     Если (!InFunction(Widget.ToSharedRef()))
200       Возвращает false
205 Возвращает true
```

<a id="sym-888618"></a>

## UOperatorStackEditorSubsystem::RefreshCustomizationWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 208 · function

```
void UOperatorStackEditorSubsystem::RefreshCustomizationWidget(UObject * InContext,bool bInForce)
```

AST · строки 208–220

```
210 Если (IsValid(InContext))
212   Перебор — for (TSharedPtr<FOperatorStackEditorTabInstance>& TabInstance : TabInstances)
214     Если (TabInstance.IsValid() && TabInstance->RefreshTab(InContext, bInForce))
216       Завершает вызов без значения
```

<a id="sym-888619"></a>

## UOperatorStackEditorSubsystem::FocusCustomizationWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 222 · function

```
void UOperatorStackEditorSubsystem::FocusCustomizationWidget(const UObject * InContext,FName InIdentifier)
```

AST · строки 222–234

```
224 Если (IsValid(InContext))
226   Перебор — for (TSharedPtr<FOperatorStackEditorTabInstance>& TabInstance : TabInstances)
228     Если (TabInstance.IsValid() && TabInstance->FocusTab(InContext, InIdentifier))
230       Завершает вызов без значения
```

<a id="sym-888620"></a>

## UOperatorStackEditorSubsystem::GetCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 236 · function

```
UOperatorStackEditorStackCustomization * UOperatorStackEditorSubsystem::GetCustomization(const FName & InName) const
```

AST · строки 236–244

```
238 Если (const TObjectPtr<UOperatorStackEditorStackCustomization>* Customization = CustomizationStacks.Find(InName))
240   Возвращает *Customization
243 Возвращает nullptr
```

<a id="sym-888621"></a>

## UOperatorStackEditorSubsystem::ScanForStackCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 246 · function

```
void UOperatorStackEditorSubsystem::ScanForStackCustomizations()
```

AST · строки 246–256

```
248 Перебор — for (UClass* const Class : TObjectRange<UClass>())
250   Если (Class && Class->IsChildOf(UOperatorStackEditorStackCustomization::StaticClass()))
252     Объявляет — const TSubclassOf<UOperatorStackEditorStackCustomization> ScannedClass(Class);
253     Вызывает RegisterStackCustomization(ScannedClass)
```

<a id="sym-888622"></a>

## UOperatorStackEditorSubsystem::OnWidgetDestroyed

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 258 · function

```
void UOperatorStackEditorSubsystem::OnWidgetDestroyed(int32 InPanelId)
```

Передаёт управление CustomizationWidgets.Remove с аргументами InPanelId. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает CustomizationWidgets.Remove(InPanelId)
```

<a id="sym-888623"></a>

## UOperatorStackEditorSubsystem::OnLevelEditorCreated

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Subsystems/OperatorStackEditorSubsystem.cpp, строка 263 · function

```
void UOperatorStackEditorSubsystem::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 263–279

```
265 Цикл — for (TArray<TSharedPtr<FOperatorStackEditorTabInstance>>::TIterator It(TabInstances); It; ++It)
267   Если (!It->IsValid() || !(*It)->GetLevelEditor().IsValid())
269     Вызывает It.RemoveCurrent()
273 Если (InLevelEditor.IsValid())
275   Объявляет — const TSharedRef<FOperatorStackEditorTabInstance> TabInstance = MakeShared<FOperatorStackEditorTabInstance>(InLevelEditor.ToSharedRef());
276   Вызывает TabInstances.Emplace(TabInstance)
277   Вызывает TabInstance->RegisterTab()
```

<a id="sym-888624"></a>

## FOperatorStackEditorDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/DragDropOps/OperatorStackEditorDragDropOp.h, строка 16 · function

```
FOperatorStackEditorDragDropOp::DRAG_DROP_OPERATOR_TYPE(FOperatorStackEditorDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 16–29

```
20 Объявляет — TSharedRef<FOperatorStackEditorDragDropOp> DragDropOp = MakeShared<FOperatorStackEditorDragDropOp>();
21 Записывает в DragDropOp->DraggedItems значение InItems
22 Записывает в DragDropOp->CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
23 Записывает в DragDropOp->MouseCursor значение EMouseCursor::GrabHandClosed
25 Вызывает DragDropOp->SetupDefaults()
26 Вызывает DragDropOp->Construct()
28 Возвращает DragDropOp
```

<a id="sym-888625"></a>

## FOperatorStackEditorDragDropOp::GetDraggedItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/DragDropOps/OperatorStackEditorDragDropOp.h, строка 31 · function

```
const TArray<TSharedPtr<FOperatorStackEditorItem>> & FOperatorStackEditorDragDropOp::GetDraggedItems() const
```

Границы Ctags · строки 31–34

```
33 Возвращает DraggedItems
```

<a id="sym-888626"></a>

## FOperatorStackEditorDragDropOp::SetDropZone

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/DragDropOps/OperatorStackEditorDragDropOp.h, строка 36 · function

```
void FOperatorStackEditorDragDropOp::SetDropZone(const TOptional<EItemDropZone> & InDropZone)
```

Выполняет присваивание DropZone из InDropZone. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в DropZone значение InDropZone
```

<a id="sym-888627"></a>

## FOperatorStackEditorDragDropOp::GetDropZone

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/DragDropOps/OperatorStackEditorDragDropOp.h, строка 41 · function

```
TOptional<EItemDropZone> FOperatorStackEditorDragDropOp::GetDropZone() const
```

AST · строки 41–44

```
43 Возвращает DropZone
```

<a id="sym-888628"></a>

## SOperatorStackEditorPanel::~SOperatorStackEditorPanel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 18 · function

```
SOperatorStackEditorPanel::~SOperatorStackEditorPanel()
```

AST · строки 18–24

```
20 Если (UOperatorStackEditorSubsystem* EditorSubsystem = UOperatorStackEditorSubsystem::Get())
22   Вызывает EditorSubsystem->OnWidgetDestroyed(PanelId)
```

<a id="sym-888629"></a>

## SOperatorStackEditorPanel::Construct

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 26 · function

```
void SOperatorStackEditorPanel::Construct(const FArguments & InArgs)
```

AST · строки 26–78

```
28 Записывает в PanelId значение InArgs._PanelId
31 Записывает в Context значение MakeShared<FOperatorStackEditorContext>()
34 Записывает в DetailColumnSize значение MakeShared<FDetailColumnSizeData>()
35 Вызывает DetailColumnSize->SetRightColumnMinWidth(60.0f)
36 Вызывает DetailColumnSize->SetValueColumnWidth(0.6f)
38 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar to switch between different stacks + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(0.f, SOperatorStackEditorStack::Padding) [ SAssignNew(WidgetToolbar, SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarThickness(FVector2D(1.f)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(3.f) ] // Widget for each stacks + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(WidgetSwitcher, SWidgetSwitcher) ] ]
70 Объявляет — const UOperatorStackEditorSubsystem* EditorSubsystem = UOperatorStackEditorSubsystem::Get();
71 Вызывает EditorSubsystem->ForEachCustomization([this](UOperatorStackEditorStackCustomization* InCustomization) { AddSlot(InCustomization); return true; })
77 Вызывает UpdateSlots()
```

<a id="sym-888630"></a>

## SOperatorStackEditorPanel::Construct::__anonc981ae420102

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 72 · function

```
SOperatorStackEditorPanel::Construct::__anonc981ae420102(UOperatorStackEditorStackCustomization* InCustomization)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [this]
73 Вызывает AddSlot(InCustomization)
74 Возвращает true
```

<a id="sym-888631"></a>

## SOperatorStackEditorPanel::SetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 80 · function

```
void SOperatorStackEditorPanel::SetContext(const FOperatorStackEditorContext & InContext)
```

AST · строки 80–84

```
82 Записывает в Context значение MakeShared<FOperatorStackEditorContext>(InContext)
83 Вызывает RefreshContext()
```

<a id="sym-888632"></a>

## SOperatorStackEditorPanel::SetActiveCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 86 · function

```
void SOperatorStackEditorPanel::SetActiveCustomization(const FName & InCustomization)
```

AST · строки 86–93

```
88 Если (WidgetSwitcher.IsValid() && NamedStackIndexes.Contains(InCustomization))
90   Объявляет — const int32* WidgetIdx = NamedStackIndexes.Find(InCustomization);
91   Вызывает WidgetSwitcher->SetActiveWidgetIndex(*WidgetIdx)
```

<a id="sym-888633"></a>

## SOperatorStackEditorPanel::SetToolbarCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 95 · function

```
void SOperatorStackEditorPanel::SetToolbarCustomizations(const TArray<FName> & InCustomizations)
```

AST · строки 95–126

```
97 Если (!WidgetToolbar.IsValid() || !WidgetSwitcher.IsValid())
99   Завершает вызов без значения
102 Вызывает WidgetToolbar->ClearChildren()
103 Цикл — for (int32 SlotIdx = 0; SlotIdx < WidgetSwitcher->GetNumWidgets(); SlotIdx++)
105   Если (TSharedPtr<SWidget> SlotWidget = WidgetSwitcher->GetWidget(SlotIdx))
107     Вызывает WidgetSwitcher->RemoveSlot(SlotWidget.ToSharedRef())
111 Объявляет — const UOperatorStackEditorSubsystem* EditorSubsystem = UOperatorStackEditorSubsystem::Get();
113 Перебор — for (const FName& CustomizationName : InCustomizations)
115   Объявляет — const UOperatorStackEditorStackCustomization* Customization = EditorSubsystem->GetCustomization(CustomizationName);
117   Если (!Customization)
119     Переходит к следующей итерации — continue;
122   Вызывает AddSlot(Customization)
125 Вызывает UpdateSlots()
```

<a id="sym-888634"></a>

## SOperatorStackEditorPanel::GetToolbarCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 128 · function

```
void SOperatorStackEditorPanel::GetToolbarCustomizations(TArray<UOperatorStackEditorStackCustomization * > & OutCustomizations)
```

AST · строки 128–135

```
130 Вызывает OutCustomizations.Empty(CustomizationStacks.Num())
131 Вызывает Algo::Transform(CustomizationStacks, OutCustomizations, [](const TSharedRef<SOperatorStackEditorStack>& InStack) { return InStack->GetStackCustomization(); })
```

<a id="sym-888635"></a>

## SOperatorStackEditorPanel::GetToolbarCustomizations::__anonc981ae420202

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 132 · function

```
SOperatorStackEditorPanel::GetToolbarCustomizations::__anonc981ae420202(const TSharedRef<SOperatorStackEditorStack>& InStack)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Возвращает InStack->GetStackCustomization()
```

<a id="sym-888636"></a>

## SOperatorStackEditorPanel::ShowToolbarCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 137 · function

```
void SOperatorStackEditorPanel::ShowToolbarCustomization(FName InCustomization)
```

AST · строки 137–143

```
139 Если (const int32* CustomizationIdx = NamedStackIndexes.Find(InCustomization))
141   Вызывает VisibleCustomizations.Add(*CustomizationIdx)
```

<a id="sym-888637"></a>

## SOperatorStackEditorPanel::HideToolbarCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 145 · function

```
void SOperatorStackEditorPanel::HideToolbarCustomization(FName InCustomization)
```

AST · строки 145–151

```
147 Если (const int32* CustomizationIdx = NamedStackIndexes.Find(InCustomization))
149   Вызывает VisibleCustomizations.Remove(*CustomizationIdx)
```

<a id="sym-888638"></a>

## SOperatorStackEditorPanel::SetToolbarVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 153 · function

```
void SOperatorStackEditorPanel::SetToolbarVisibility(bool bInVisible)
```

AST · строки 153–161

```
155 Если (!WidgetToolbar.IsValid())
157   Завершает вызов без значения
160 Вызывает WidgetToolbar->SetVisibility(bInVisible ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-888639"></a>

## SOperatorStackEditorPanel::SetKeyframeHandler

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 163 · function

```
void SOperatorStackEditorPanel::SetKeyframeHandler(TSharedPtr<IDetailKeyframeHandler> InKeyframeHandler)
```

AST · строки 163–167

```
165 Записывает в KeyframeHandler значение InKeyframeHandler
166 Вызывает RefreshContext()
```

<a id="sym-888640"></a>

## SOperatorStackEditorPanel::SetDetailColumnSize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 169 · function

```
void SOperatorStackEditorPanel::SetDetailColumnSize(TSharedPtr<FDetailColumnSizeData> InDetailColumnSize)
```

AST · строки 169–173

```
171 Записывает в DetailColumnSize значение InDetailColumnSize
172 Вызывает RefreshContext()
```

<a id="sym-888641"></a>

## SOperatorStackEditorPanel::SetPanelTag

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 175 · function

```
void SOperatorStackEditorPanel::SetPanelTag(FName InTag)
```

Выполняет присваивание PanelTag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в PanelTag значение InTag
```

<a id="sym-888642"></a>

## SOperatorStackEditorPanel::RefreshContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 180 · function

```
void SOperatorStackEditorPanel::RefreshContext()
```

Передаёт управление UpdateSlots без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает UpdateSlots()
```

<a id="sym-888643"></a>

## SOperatorStackEditorPanel::GetItemTree

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 185 · function

```
const FOperatorStackEditorTree & SOperatorStackEditorPanel::GetItemTree(UOperatorStackEditorStackCustomization * InCustomization)
```

Границы Ctags с фрагментами · строки 185–190

```
187 Объявляет — const FOperatorStackEditorTree* Tree = CustomizationTrees.Find(InCustomization);
188 Операция — check(Tree) return *Tree
```

<a id="sym-888644"></a>

## SOperatorStackEditorPanel::SaveItemExpansionState

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 192 · function

```
void SOperatorStackEditorPanel::SaveItemExpansionState(uint32 InItem,bool bInExpanded)
```

Передаёт управление ItemExpansionState.Add с аргументами InItem, bInExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает ItemExpansionState.Add(InItem, bInExpanded)
```

<a id="sym-888645"></a>

## SOperatorStackEditorPanel::GetItemExpansionState

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 197 · function

```
bool SOperatorStackEditorPanel::GetItemExpansionState(uint32 InItem,bool & bOutExpanded)
```

AST · строки 197–206

```
199 Если (const bool* bExpanded = ItemExpansionState.Find(InItem))
201   Записывает в bOutExpanded значение *bExpanded
202   Возвращает true
205 Возвращает false
```

<a id="sym-888646"></a>

## SOperatorStackEditorPanel::GetToolbarButtonVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 208 · function

```
EVisibility SOperatorStackEditorPanel::GetToolbarButtonVisibility(int32 InIdx) const
```

AST · строки 208–211

```
210 Возвращает VisibleCustomizations.Contains(InIdx) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-888647"></a>

## SOperatorStackEditorPanel::AddSlot

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 213 · function

```
void SOperatorStackEditorPanel::AddSlot(const UOperatorStackEditorStackCustomization * InCustomizationStack)
```

AST · строки 213–277

```
215 Если (!WidgetToolbar.IsValid() || !WidgetSwitcher.IsValid())
217   Завершает вызов без значения
220 Объявляет — const FText& Label = InCustomizationStack->GetLabel();
221 Объявляет — const FName& Identifier = InCustomizationStack->GetIdentifier();
222 Объявляет — const FSlateBrush* Icon = InCustomizationStack->GetIcon();
225 Операция — WidgetSwitcher->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(SOperatorStackEditorStack::Padding, 0.f) [ SNew(SBox) .Padding(0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ]
236 Объявляет — int32 WidgetIdx = WidgetSwitcher->GetNumWidgets() - 1;
239 Операция — WidgetToolbar->AddSlot() .Padding(SOperatorStackEditorStack::Padding) [ SNew(SBox) .Padding(FMargin(0.0f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SOperatorStackEditorPanel::OnToolbarButtonClicked, WidgetIdx) .IsChecked(this, &SOperatorStackEditorPanel::IsToolbarButtonActive, WidgetIdx) .Visibility(this, &SOperatorStackEditorPanel::GetToolbarButtonVisibility, WidgetIdx) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(12.f, 12.f)) .Image(Icon) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) ] ] ] ]
275 Вызывает NamedStackIndexes.Emplace(Identifier, WidgetIdx)
276 Вызывает VisibleCustomizations.Add(WidgetIdx)
```

<a id="sym-888648"></a>

## SOperatorStackEditorPanel::UpdateSlots

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 279 · function

```
void SOperatorStackEditorPanel::UpdateSlots()
```

AST с фрагментами · строки 279–308

```
281 Объявляет — const UOperatorStackEditorSubsystem* EditorSubsystem = UOperatorStackEditorSubsystem::Get();
283 Вызывает CustomizationStacks.Empty(NamedStackIndexes.Num())
285 Перебор — for (const TPair<FName, int32>& NamedSlot : NamedStackIndexes)
287   Если (const TSharedPtr<SBox> Box = StaticCastSharedPtr<SBox>(WidgetSwitcher->GetWidget(NamedSlot.Value)))
289     Объявляет — UOperatorStackEditorStackCustomization* Customization = EditorSubsystem->GetCustomization(NamedSlot.Key);
291     Вызывает check(Customization)
293     Объявляет — FOperatorStackEditorTree& ItemTree = CustomizationTrees.Add(Customization, FOperatorStackEditorTree(Customization, Context));
295     Объявляет — TSharedRef<SOperatorStackEditorStack> Stack = SNew(SOperatorStackEditorStack, SharedThis(this), Customization, nullptr);
296     Вызывает CustomizationStacks.Add(Stack)
298     Вызывает Box->SetContent( Stack )
302     Если (Context.IsValid() && Customization->ShouldFocusCustomization(*Context))
304       Вызывает SetActiveCustomization(Customization->GetIdentifier())
```

<a id="sym-888649"></a>

## SOperatorStackEditorPanel::OnToolbarButtonClicked

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 310 · function

```
void SOperatorStackEditorPanel::OnToolbarButtonClicked(ECheckBoxState InState,int32 InWidgetIdx)
```

AST · строки 310–321

```
312 Если (!WidgetSwitcher.IsValid() || InWidgetIdx == INDEX_NONE)
314   Завершает вызов без значения
317 Вызывает WidgetSwitcher->SetActiveWidgetIndex(InWidgetIdx)
320 Вызывает FilterItemsAsync(LastSearch)
```

<a id="sym-888650"></a>

## SOperatorStackEditorPanel::IsToolbarButtonActive

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 323 · function

```
ECheckBoxState SOperatorStackEditorPanel::IsToolbarButtonActive(int32 InWidgetIdx) const
```

AST · строки 323–333

```
325 Если (!WidgetSwitcher.IsValid() || InWidgetIdx == INDEX_NONE)
327   Возвращает ECheckBoxState::Undetermined
330 Возвращает WidgetSwitcher->GetActiveWidgetIndex() == InWidgetIdx ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-888651"></a>

## SOperatorStackEditorPanel::FilterItemsAsync

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 335 · function

```
void SOperatorStackEditorPanel::FilterItemsAsync(const FText & InNewSearch,float InDelay)
```

AST · строки 335–359

```
337 Записывает в LastSearch значение InNewSearch
340 Если (LastSearchHandle.IsValid())
342   Вызывает FTSTicker::RemoveTicker(LastSearchHandle)
343   Вызывает LastSearchHandle.Reset()
347 Записывает в LastSearchHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float)->bool { const int32 Index = WidgetSwitcher->GetActiveWidgetIndex(); if (CustomizationStacks.IsValidIndex(Index)) { CustomizationStacks[Index]->FilterItems(LastSearch); } return false; } ), FMath::Abs(InDelay))
```

<a id="sym-888652"></a>

## SOperatorStackEditorPanel::FilterItemsAsync::__anonc981ae420302

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.cpp, строка 348 · function

```
bool SOperatorStackEditorPanel::FilterItemsAsync::__anonc981ae420302(float)
```

Лямбда AST · строки 348–357

```
347 Захват лямбды — [this]
349 Объявляет — const int32 Index = WidgetSwitcher->GetActiveWidgetIndex();
351 Если (CustomizationStacks.IsValidIndex(Index))
353   Вызывает CustomizationStacks[Index]->FilterItems(LastSearch)
356 Возвращает false
```

<a id="sym-888653"></a>

## SOperatorStackEditorPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 23 · function

```
SOperatorStackEditorPanel::SLATE_BEGIN_ARGS(SOperatorStackEditorPanel)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-888654"></a>

## SOperatorStackEditorPanel::SLATE_ARGUMENT

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 24 · prototype

```
SOperatorStackEditorPanel::SLATE_ARGUMENT(int32,PanelId)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-888655"></a>

## SOperatorStackEditorPanel::Construct

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 29 · prototype

```
void SOperatorStackEditorPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0889.md#sym-888629)

<a id="sym-888656"></a>

## SOperatorStackEditorPanel::SetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 32 · prototype

```
void SOperatorStackEditorPanel::SetContext(const FOperatorStackEditorContext & InContext)
```

[Разбор связанной реализации](symbols-0889.md#sym-888631)

Комментарий исходника

```
~ Begin SOperatorStackEditorWidget
```

<a id="sym-888657"></a>

## SOperatorStackEditorPanel::SetActiveCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 33 · prototype

```
void SOperatorStackEditorPanel::SetActiveCustomization(const FName & InCustomization)
```

[Разбор связанной реализации](symbols-0889.md#sym-888632)

<a id="sym-888658"></a>

## SOperatorStackEditorPanel::SetToolbarCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 34 · prototype

```
void SOperatorStackEditorPanel::SetToolbarCustomizations(const TArray<FName> & InCustomizations)
```

[Разбор связанной реализации](symbols-0889.md#sym-888633)

<a id="sym-888659"></a>

## SOperatorStackEditorPanel::GetToolbarCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 35 · prototype

```
void SOperatorStackEditorPanel::GetToolbarCustomizations(TArray<UOperatorStackEditorStackCustomization * > & OutCustomizations)
```

[Разбор связанной реализации](symbols-0889.md#sym-888634)

<a id="sym-888660"></a>

## SOperatorStackEditorPanel::ShowToolbarCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 36 · prototype

```
void SOperatorStackEditorPanel::ShowToolbarCustomization(FName InCustomization)
```

[Разбор связанной реализации](symbols-0889.md#sym-888636)

<a id="sym-888661"></a>

## SOperatorStackEditorPanel::HideToolbarCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 37 · prototype

```
void SOperatorStackEditorPanel::HideToolbarCustomization(FName InCustomization)
```

[Разбор связанной реализации](symbols-0889.md#sym-888637)

<a id="sym-888662"></a>

## SOperatorStackEditorPanel::SetToolbarVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 38 · prototype

```
void SOperatorStackEditorPanel::SetToolbarVisibility(bool bInVisible)
```

[Разбор связанной реализации](symbols-0889.md#sym-888638)

<a id="sym-888663"></a>

## SOperatorStackEditorPanel::SetKeyframeHandler

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 39 · prototype

```
void SOperatorStackEditorPanel::SetKeyframeHandler(TSharedPtr<IDetailKeyframeHandler> InKeyframeHandler)
```

[Разбор связанной реализации](symbols-0889.md#sym-888639)

<a id="sym-888664"></a>

## SOperatorStackEditorPanel::SetDetailColumnSize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 40 · prototype

```
void SOperatorStackEditorPanel::SetDetailColumnSize(TSharedPtr<FDetailColumnSizeData> InDetailColumnSize)
```

[Разбор связанной реализации](symbols-0889.md#sym-888640)

<a id="sym-888665"></a>

## SOperatorStackEditorPanel::SetPanelTag

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 41 · prototype

```
void SOperatorStackEditorPanel::SetPanelTag(FName InTag)
```

[Разбор связанной реализации](symbols-0889.md#sym-888641)

<a id="sym-888666"></a>

## SOperatorStackEditorPanel::RefreshContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 42 · prototype

```
void SOperatorStackEditorPanel::RefreshContext()
```

[Разбор связанной реализации](symbols-0889.md#sym-888642)

<a id="sym-888667"></a>

## SOperatorStackEditorPanel::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 43 · function

```
FOperatorStackEditorContextPtr SOperatorStackEditorPanel::GetContext() const
```

AST · строки 43–46

```
45 Возвращает Context
```

<a id="sym-888668"></a>

## SOperatorStackEditorPanel::GetPanelId

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 47 · function

```
int32 SOperatorStackEditorPanel::GetPanelId() const
```

AST · строки 47–50

```
49 Возвращает PanelId
```

<a id="sym-888669"></a>

## SOperatorStackEditorPanel::GetPanelTag

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 51 · function

```
FName SOperatorStackEditorPanel::GetPanelTag() const
```

AST · строки 51–54

```
53 Возвращает PanelTag
```

<a id="sym-888670"></a>

## SOperatorStackEditorPanel::GetItemTree

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 57 · prototype

```
const FOperatorStackEditorTree & SOperatorStackEditorPanel::GetItemTree(UOperatorStackEditorStackCustomization * InCustomization)
```

[Разбор связанной реализации](symbols-0889.md#sym-888643)

<a id="sym-888671"></a>

## SOperatorStackEditorPanel::SaveItemExpansionState

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 59 · prototype

```
void SOperatorStackEditorPanel::SaveItemExpansionState(uint32 InItem,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0889.md#sym-888644)

<a id="sym-888672"></a>

## SOperatorStackEditorPanel::GetItemExpansionState

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 61 · prototype

```
bool SOperatorStackEditorPanel::GetItemExpansionState(uint32 InItem,bool & bOutExpanded)
```

[Разбор связанной реализации](symbols-0889.md#sym-888645)

<a id="sym-888673"></a>

## SOperatorStackEditorPanel::GetKeyframeHandler

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 63 · function

```
TSharedPtr<IDetailKeyframeHandler> SOperatorStackEditorPanel::GetKeyframeHandler() const
```

AST · строки 63–66

```
65 Возвращает KeyframeHandler
```

<a id="sym-888674"></a>

## SOperatorStackEditorPanel::GetDetailColumnSize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 68 · function

```
TSharedPtr<FDetailColumnSizeData> SOperatorStackEditorPanel::GetDetailColumnSize() const
```

AST · строки 68–71

```
70 Возвращает DetailColumnSize
```

<a id="sym-888675"></a>

## SOperatorStackEditorPanel::GetLastSearch

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 73 · function

```
const FText & SOperatorStackEditorPanel::GetLastSearch() const
```

Границы Ctags · строки 73–76

```
75 Возвращает LastSearch
```

<a id="sym-888676"></a>

## SOperatorStackEditorPanel::FilterItemsAsync

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 78 · prototype

```
void SOperatorStackEditorPanel::FilterItemsAsync(const FText & InNewSearch,float InDelay=0.f)
```

[Разбор связанной реализации](symbols-0889.md#sym-888651)

<a id="sym-888677"></a>

## SOperatorStackEditorPanel::GetToolbarButtonVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 82 · prototype

```
EVisibility SOperatorStackEditorPanel::GetToolbarButtonVisibility(int32 InIdx) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888646)

Комментарий исходника

```
Is the toolbar button active
```

<a id="sym-888678"></a>

## SOperatorStackEditorPanel::AddSlot

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 85 · prototype

```
void SOperatorStackEditorPanel::AddSlot(const UOperatorStackEditorStackCustomization * InCustomizationStack)
```

[Разбор связанной реализации](symbols-0889.md#sym-888647)

Комментарий исходника

```
Adds a new widget slot for toolbar and switcher
```

<a id="sym-888679"></a>

## SOperatorStackEditorPanel::UpdateSlots

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 88 · prototype

```
void SOperatorStackEditorPanel::UpdateSlots()
```

[Разбор связанной реализации](symbols-0889.md#sym-888648)

Комментарий исходника

```
Update the slots content with actual widget
```

<a id="sym-888680"></a>

## SOperatorStackEditorPanel::OnToolbarButtonClicked

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 91 · prototype

```
void SOperatorStackEditorPanel::OnToolbarButtonClicked(ECheckBoxState InState,int32 InWidgetIdx)
```

[Разбор связанной реализации](symbols-0889.md#sym-888649)

Комментарий исходника

```
Switch view when toolbar button is clicked
```

<a id="sym-888681"></a>

## SOperatorStackEditorPanel::IsToolbarButtonActive

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorPanel.h, строка 94 · prototype

```
ECheckBoxState SOperatorStackEditorPanel::IsToolbarButtonActive(int32 InWidgetIdx) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888650)

Комментарий исходника

```
Highlight active selection
```

<a id="sym-888682"></a>

## SOperatorStackEditorStack::Construct

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 52 · function

```
void SOperatorStackEditorStack::Construct(const FArguments & InArgs,const TSharedPtr<SOperatorStackEditorPanel> InMainPanel,TObjectPtr<UOperatorStackEditorStackCustomization> InCustomization,const FOperatorStackEditorItemPtr & InCustomizeItem)
```

AST · строки 52–86

```
57 Записывает в MainPanelWeak значение InMainPanel
58 Записывает в CustomizeItem значение InCustomizeItem
59 Записывает в StackCustomizationWeak значение InCustomization
61 Вызывает check(InCustomization && InMainPanel)
63 Объявляет — const FOperatorStackEditorTree& ItemTree = InMainPanel->GetItemTree(InCustomization);
65 Если (InCustomizeItem.IsValid())
67   Записывает в Items значение ItemTree.GetChildrenItems(InCustomizeItem)
69 Иначе
69   Если (const FOperatorStackEditorItemPtr RootItem = ItemTree.GetRootItem())
71     Записывает в Items значение {RootItem}
74 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ GenerateStackWidget() ]
82 Если (CustomizeItem.IsValid() && Items.IsEmpty())
84   Вызывает InMainPanel->FilterItemsAsync(InMainPanel->GetLastSearch())
```

<a id="sym-888683"></a>

## SOperatorStackEditorStack::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 88 · function

```
FOperatorStackEditorContextPtr SOperatorStackEditorStack::GetContext() const
```

AST · строки 88–96

```
90 Если (const TSharedPtr<SOperatorStackEditorPanel> MainPanel = GetMainPanel())
92   Возвращает MainPanel->GetContext()
95 Возвращает nullptr
```

<a id="sym-888684"></a>

## SOperatorStackEditorStack::OnGenerateRow

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 98 · function

```
TSharedRef<ITableRow> SOperatorStackEditorStack::OnGenerateRow(FOperatorStackEditorItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 98–101

```
100 Возвращает SNew(SOperatorStackEditorStackRow, InOwnerTable, SharedThis(this), InItem)
```

<a id="sym-888685"></a>

## SOperatorStackEditorStack::GenerateHeaderWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 103 · function

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateHeaderWidget()
```

AST · строки 103–462

```
105 Объявляет — UOperatorStackEditorStackCustomization* StackCustomization = GetStackCustomization();
106 Объявляет — const FOperatorStackEditorContextPtr Context = GetContext();
107 Объявляет — const TSharedPtr<SOperatorStackEditorPanel> MainPanel = GetMainPanel();
109 Если (!Context.IsValid())
111   Возвращает nullptr
114 Вызывает check(MainPanel.IsValid())
116 Объявляет — FOperatorStackEditorHeaderBuilder HeaderBuilder;
117 Объявляет — const FOperatorStackEditorTree& ItemTree = MainPanel->GetItemTree(StackCustomization);
120 Если (!CustomizeItem.IsValid())
122   Вызывает StackCustomization->CustomizeStackHeader(ItemTree, HeaderBuilder)
125 Иначе
127   Вызывает StackCustomization->CustomizeItemHeader(CustomizeItem, ItemTree, HeaderBuilder)
131 Записывает в CommandList значение HeaderBuilder.GetCommandList()
134 Записывает в ContextMenuName значение HeaderBuilder.GetContextMenuName()
137 Записывает в BorderColor значение HeaderBuilder.GetBorderColor()
139 Объявляет — const TSharedRef<SHorizontalBox> HorizontalHeaderWidget = SNew(SHorizontalBox);
142 Если (HeaderBuilder.GetExpandable())
145   Записывает в bHeaderExpanded значение HeaderBuilder.GetStartsExpanded()
146   Вызывает MainPanel->GetItemExpansionState(CustomizeItem->GetHash(), bHeaderExpanded)
148   Операция — HorizontalHeaderWidget->AddSlot() .AutoWidth() .Padding(Padding) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SOperatorStackExpanderButton) .StartsExpanded(bHeaderExpanded) .OnExpansionStateChanged(this, &SOperatorStackEditorStack::OnHeaderExpansionChanged) ]
161 Если (const FSlateBrush* Icon = HeaderBuilder.GetIcon())
163   Операция — HorizontalHeaderWidget->AddSlot() .AutoWidth() .Padding(Padding) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Icon) .ToolTipText(HeaderBuilder.GetTooltip()) ]
176 Если (!HeaderBuilder.GetLabel().IsEmpty())
178   Операция — HorizontalHeaderWidget->AddSlot() .AutoWidth() .Padding(Padding) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(HeaderBuilder.GetLabel()) .ToolTipText(HeaderBuilder.GetTooltip()) .Justification(ETextJustify::Center) ]
192 Операция — HorizontalHeaderWidget->AddSlot() .FillWidth(1.f) .Padding(Padding) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNullWidget::NullWidget ]
202 Объявляет — const FName& ActionMenuName = HeaderBuilder.GetToolbarMenuName();
203 Объявляет — const UToolMenu* ActionMenu = !ActionMenuName.IsNone() ? UToolMenus::Get()->FindMenu(ActionMenuName) : nullptr;
207 Если (ActionMenu)
209   Операция — HorizontalHeaderWidget->AddSlot() .Padding(Padding) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(25.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ GenerateMenuWidget(ActionMenuName) ] ] ]
227 Объявляет — const TSharedPtr<FCustomDetailsViewItemId> PropertyId = HeaderBuilder.GetProperty();
228 Если (CustomizeItem.IsValid() && PropertyId.IsValid())
230   Объявляет — const FCustomDetailsViewItemId& ItemId = *PropertyId.Get();
232   Объявляет — FCustomDetailsViewArgs HeaderCustomViewArgs;
234   Записывает в HeaderCustomViewArgs.bShowCategories значение false
235   Записывает в HeaderCustomViewArgs.KeyframeHandler значение MainPanel->GetKeyframeHandler()
236   Записывает в HeaderCustomViewArgs.bAllowGlobalExtensions значение true
237   Вызывает HeaderCustomViewArgs.ItemAllowList.Allow(ItemId)
238   Вызывает HeaderCustomViewArgs.WidgetTypeAllowList.Allow(ECustomDetailsViewWidgetType::Value)
239   Вызывает HeaderCustomViewArgs.WidgetTypeAllowList.Allow(ECustomDetailsViewWidgetType::Extensions)
241   Записывает в HeaderDetailsView значение CreateDetailsView(HeaderCustomViewArgs, *CustomizeItem)
243   Если (const TSharedPtr<ICustomDetailsViewItem> HeaderCustomDetailsViewItem = HeaderDetailsView->FindItem(ItemId))
245     Вызывает HeaderCustomDetailsViewItem->MakeWidget(nullptr, nullptr)
248     Объявляет — const TSharedPtr<SWidget> HeaderPropertyValueWidget = HeaderCustomDetailsViewItem->GetWidget(ECustomDetailsViewWidgetType::Value);
249     Если (HeaderPropertyValueWidget.IsValid())
251       Операция — HorizontalHeaderWidget->AddSlot() .AutoWidth() .MaxWidth(25.0f) .Padding(Padding) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ HeaderPropertyValueWidget.ToSharedRef() ]
263     Объявляет — const TSharedPtr<SWidget> HeaderPropertyExtensionWidget = HeaderCustomDetailsViewItem->GetWidget(ECustomDetailsViewWidgetType::Extensions);
264     Если (HeaderPropertyExtensionWidget.IsValid())
266       Операция — HorizontalHeaderWidget->AddSlot() .AutoWidth() .MaxWidth(25.0f) .Padding(Padding) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ HeaderPropertyExtensionWidget.ToSharedRef() ]
279 Объявляет — const TSharedPtr<SVerticalBox> VerticalHeaderWidget = SNew(SVerticalBox);
281 Если (HorizontalHeaderWidget->NumSlots() > 0)
283   Операция — VerticalHeaderWidget->AddSlot() .Padding(Padding) .AutoHeight() [ HorizontalHeaderWidget ]
292 Если (HeaderBuilder.GetSearchAllowed())
294   Записывает в SearchableKeywords значение HeaderBuilder.GetSearchKeywords()
297   Если (!CustomizeItem.IsValid())
300     Операция — VerticalHeaderWidget->AddSlot() .Padding(Padding) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .InitialText(MainPanel->GetLastSearch()) .HintText(LOCTEXT("OperatorStackEditorStackSearchHint", "Search items")) .OnTextChanged(this, &SOperatorStackEditorStack::OnSearchTextChanged) .OnTextCommitted(this, &SOperatorStackEditorStack::OnSearchTextCommitted) ]
312     Если (!HeaderBuilder.GetSearchPinnedKeywords().IsEmpty())
314       Объявляет — const TSharedPtr<SScrollBox> SearchScroll = SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarThickness(FVector2D(3.f));
318       Объявляет — auto CreatePinnedButton = [this](const FString& InPinnedKeyword)->TSharedRef<SWidget> { return SNew(SBox) .Padding(FMargin(0.0f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SOperatorStackEditorStack::OnSearchPinnedKeyword, InPinnedKeyword) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(FText::FromString(InPinnedKeyword)) ] ]; };
334       Перебор — for (const FString& PinnedKeyword : HeaderBuilder.GetSearchPinnedKeywords())
336         Операция — SearchScroll->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(Padding) [ CreatePinnedButton(PinnedKeyword) ]
345       Операция — VerticalHeaderWidget->AddSlot() .Padding(Padding) .AutoHeight() [ SearchScroll.ToSharedRef() ]
356 Объявляет — const FName& ToolMenuName = HeaderBuilder.GetToolMenuName();
357 Объявляет — const UToolMenu* ToolMenu = !ToolMenuName.IsNone() ? UToolMenus::Get()->FindMenu(ToolMenuName) : nullptr;
361 Если (ToolMenu)
363   Объявляет — const TSharedRef<SWidget> MenuButtonWidget = SNew(SComboButton) .ToolTipText(HeaderBuilder.GetToolMenuLabel()) .OnGetMenuContent(this, &SOperatorStackEditorStack::GenerateMenuWidget, ToolMenuName) .HasDownArrow(false) .ContentPadding(FMargin(Padding)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(Padding) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(HeaderBuilder.GetToolMenuIcon()) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(Padding) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(HeaderBuilder.GetToolMenuLabel()) ] ];
392   Операция — VerticalHeaderWidget->AddSlot() .Padding(Padding) .AutoHeight() [ SNew(SPositiveActionButton) .Icon(HeaderBuilder.GetToolMenuIcon()) .Text(HeaderBuilder.GetToolMenuLabel()) .ToolTipText(HeaderBuilder.GetToolMenuLabel()) .OnGetMenuContent(this, &SOperatorStackEditorStack::GenerateMenuWidget, ToolMenuName) ]
404 Если (CustomizeItem.IsValid())
406   Записывает в MessageBoxText значение HeaderBuilder.GetMessageBoxText()
407   Записывает в MessageBoxType значение HeaderBuilder.GetMessageBoxType()
410   Операция — VerticalHeaderWidget->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SOverlay) .Visibility(this, &SOperatorStackEditorStack::GetMessageBoxVisibility) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SColorBlock) .Color(this, &SOperatorStackEditorStack::GetMessageBoxBackgroundColor) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(Padding) .AutoWidth() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .OverrideScreenSize(FVector2D(16.f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Visibility(this, &SOperatorStackEditorStack::GetMessageBoxIconVisibility) .Image(this, &SOperatorStackEditorStack::GetMessageBoxIcon) ] ] + SHorizontalBox::Slot() .Padding(Padding) .FillWidth(1.f) [ SNew(STextBlock) .Justification(ETextJustify::Left) .ColorAndOpacity(FLinearColor::White) .Text(HeaderBuilder.GetMessageBoxText()) ] ] ]
456 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .OnMouseButtonDown(this, &SOperatorStackEditorStack::OnHeaderMouseButtonDown) [ VerticalHeaderWidget.ToSharedRef() ]
```

<a id="sym-888686"></a>

## SOperatorStackEditorStack::GenerateHeaderWidget::__anonc2684e680102

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 319 · function

```
TSharedRef<SWidget> SOperatorStackEditorStack::GenerateHeaderWidget::__anonc2684e680102(const FString& InPinnedKeyword)
```

Лямбда AST · строки 319–332

```
318 Захват лямбды — [this]
320 Возвращает SNew(SBox) .Padding(FMargin(0.0f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SOperatorStackEditorStack::OnSearchPinnedKeyword, InPinnedKeyword) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(FText::FromString(InPinnedKeyword)) ] ]
```

<a id="sym-888687"></a>

## SOperatorStackEditorStack::GenerateBodyWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 464 · function

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateBodyWidget()
```

AST с фрагментами · строки 464–629

```
466 Объявляет — UOperatorStackEditorStackCustomization* StackCustomization = GetStackCustomization();
467 Объявляет — const TSharedPtr<SOperatorStackEditorPanel> MainPanel = GetMainPanel();
469 Вызывает check(MainPanel.IsValid())
471 Объявляет — const FOperatorStackEditorTree& ItemTree = MainPanel->GetItemTree(StackCustomization);
473 Объявляет — FText EmptyBodyDefaultText = LOCTEXT("EmptyBodyText", "Select a supported item to display it here");
475 Объявляет — auto GetItemWidget = [this, MainPanel](const FOperatorStackEditorBodyBuilder& InItem)->TSharedPtr<SWidget> { // We have set a custom widget for this body if (TSharedPtr<SWidget> CustomWidget = InItem.GetCustomWidget()) { return CustomWidget; } // Only build details view if we allow it if (InItem.GetShowDetailsView()) { FCustomDetailsViewArgs BodyCustomViewArgs; BodyCustomViewArgs.bShowCategories = false; BodyCustomViewArgs.KeyframeHandler = MainPanel->GetKeyframeHandler(); BodyCustomViewArgs.bAllowGlobalExtensions = true; BodyCustomViewArgs.ColumnSizeData = MainPanel->GetDetailColumnSize(); for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetDisallowedDetailsViewItems()) { BodyCustomViewArgs.ItemAllowList.Disallow(DetailsViewId.Get()); } for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetAllowedDetailsViewItems()) { BodyCustomViewArgs.ItemAllowList.Allow(DetailsViewId.Get()); } for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetCollapsedDetailsViewItems()) { BodyCustomViewArgs.ExpansionState.Add(DetailsViewId.Get(), ECustomDetailsViewExpansion::Collapsed); } for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetExpandedDetailsViewItems()) { BodyCustomViewArgs.ExpansionState.Add(DetailsViewId.Get(), ECustomDetailsViewExpansion::SelfAndChildrenExpanded); } const FOperatorStackEditorItem* DetailViewItem = InItem.GetDetailsViewItem().IsValid() ? InItem.GetDetailsViewItem().Get() : CustomizeItem.Get(); BodyDetailsView = CreateDetailsView(BodyCustomViewArgs, *DetailViewItem); return BodyDetailsView; } return nullptr; };
525 Если (!CustomizeItem.IsValid() && !Items.IsEmpty())
527   Вызывает check(Items.Num() == 1)
529   Объявляет — FOperatorStackEditorBodyBuilder StackBodyBuilder;
530   Вызывает StackCustomization->CustomizeStackBody(ItemTree, StackBodyBuilder)
533   Если (!StackBodyBuilder.GetEmptyBodyText().IsEmpty())
535     Записывает в EmptyBodyDefaultText значение StackBodyBuilder.GetEmptyBodyText()
539   Если (TSharedPtr<SWidget> StackWidget = StackBodyBuilder.GetCustomWidget())
541     Возвращает StackWidget
545   Объявляет — TSharedPtr<SOperatorStackEditorStack> RootStack;
546   Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox) .ScrollBarPadding(FMargin(0.f)) .ScrollBarAlwaysVisible(true) .ScrollBarThickness(FVector2D(3.f)) .ScrollBarVisibility(EVisibility::Hidden) .Orientation(Orient_Vertical) + SScrollBox::Slot() .FillSize(1.f) .Padding(Padding) [ SAssignNew(RootStack, SOperatorStackEditorStack, GetMainPanel(), StackCustomization, Items[0]) ];
559   Вызывает ItemsWidgets.Add(RootStack)
561   Возвращает ScrollBox
565 Если (CustomizeItem.IsValid() && !Items.IsEmpty())
567   Объявляет — FOperatorStackEditorBodyBuilder ItemBodyBuilder;
568   Вызывает StackCustomization->CustomizeItemBody(CustomizeItem, ItemTree, ItemBodyBuilder)
570   Объявляет — TSharedRef<SVerticalBox> ParentBox = SNew(SVerticalBox);
572   Если (TSharedPtr<SWidget> BodyWidget = GetItemWidget(ItemBodyBuilder))
574     Операция — ParentBox->AddSlot() .AutoHeight() .Padding(0.f) [ BodyWidget.ToSharedRef() ]
582   Операция — ParentBox->AddSlot() .FillHeight(1.f) .Padding(0.f) [ SAssignNew(ItemsListView, SListView<FOperatorStackEditorItemPtr>) .ListViewStyle(&FOperatorStackEditorStyle::Get().GetWidgetStyle<FTableViewStyle>("ListViewStyle")) .ListItemsSource(&Items) .ClearSelectionOnClick(true) .SelectionMode(ESelectionMode::Multi) .OnKeyDownHandler(this, &SOperatorStackEditorStack::OnKeyDownHandler) .OnSelectionChanged(this, &SOperatorStackEditorStack::OnSelectionChanged) .OnGenerateRow(this, &SOperatorStackEditorStack::OnGenerateRow) ]
596   Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.f) [ ParentBox ]
606 Если (CustomizeItem.IsValid() && Items.IsEmpty())
608   Объявляет — FOperatorStackEditorBodyBuilder ItemBodyBuilder;
609   Вызывает StackCustomization->CustomizeItemBody(CustomizeItem, ItemTree, ItemBodyBuilder)
612   Если (!ItemBodyBuilder.GetEmptyBodyText().IsEmpty())
614     Записывает в EmptyBodyDefaultText значение ItemBodyBuilder.GetEmptyBodyText()
617   Возвращает GetItemWidget(ItemBodyBuilder)
621 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .LineHeightPercentage(3.f) .Text(EmptyBodyDefaultText) ]
```

<a id="sym-888688"></a>

## SOperatorStackEditorStack::GenerateBodyWidget::__anonc2684e680202

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 476 · function

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateBodyWidget::__anonc2684e680202(const FOperatorStackEditorBodyBuilder& InItem)
```

Лямбда AST · строки 476–522

```
475 Захват лямбды — [this, MainPanel]
478 Если (TSharedPtr<SWidget> CustomWidget = InItem.GetCustomWidget())
480   Возвращает CustomWidget
484 Если (InItem.GetShowDetailsView())
486   Объявляет — FCustomDetailsViewArgs BodyCustomViewArgs;
487   Записывает в BodyCustomViewArgs.bShowCategories значение false
488   Записывает в BodyCustomViewArgs.KeyframeHandler значение MainPanel->GetKeyframeHandler()
489   Записывает в BodyCustomViewArgs.bAllowGlobalExtensions значение true
490   Записывает в BodyCustomViewArgs.ColumnSizeData значение MainPanel->GetDetailColumnSize()
492   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetDisallowedDetailsViewItems())
494     Вызывает BodyCustomViewArgs.ItemAllowList.Disallow(DetailsViewId.Get())
497   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetAllowedDetailsViewItems())
499     Вызывает BodyCustomViewArgs.ItemAllowList.Allow(DetailsViewId.Get())
502   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetCollapsedDetailsViewItems())
504     Вызывает BodyCustomViewArgs.ExpansionState.Add(DetailsViewId.Get(), ECustomDetailsViewExpansion::Collapsed)
507   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : InItem.GetExpandedDetailsViewItems())
509     Вызывает BodyCustomViewArgs.ExpansionState.Add(DetailsViewId.Get(), ECustomDetailsViewExpansion::SelfAndChildrenExpanded)
512   Объявляет — const FOperatorStackEditorItem* DetailViewItem = InItem.GetDetailsViewItem().IsValid() ? InItem.GetDetailsViewItem().Get() : CustomizeItem.Get();
516   Записывает в BodyDetailsView значение CreateDetailsView(BodyCustomViewArgs, *DetailViewItem)
518   Возвращает BodyDetailsView
521 Возвращает nullptr
```

<a id="sym-888689"></a>

## SOperatorStackEditorStack::GenerateFooterWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 631 · function

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateFooterWidget()
```

AST · строки 631–693

```
633 Объявляет — UOperatorStackEditorStackCustomization* StackCustomization = GetStackCustomization();
634 Объявляет — const TSharedPtr<SOperatorStackEditorPanel> MainPanel = GetMainPanel();
636 Если (!CustomizeItem.IsValid())
638   Возвращает nullptr
641 Вызывает check(MainPanel.IsValid())
643 Объявляет — const FOperatorStackEditorTree& ItemTree = MainPanel->GetItemTree(StackCustomization);
645 Объявляет — FOperatorStackEditorFooterBuilder FooterBuilder;
646 Вызывает StackCustomization->CustomizeItemFooter(CustomizeItem, ItemTree, FooterBuilder)
649 Если (TSharedPtr<SWidget> CustomWidget = FooterBuilder.GetCustomWidget())
651   Возвращает CustomWidget
655 Если (FooterBuilder.GetShowDetailsView())
657   Объявляет — FCustomDetailsViewArgs FooterCustomViewArgs;
658   Записывает в FooterCustomViewArgs.bShowCategories значение false
659   Записывает в FooterCustomViewArgs.KeyframeHandler значение MainPanel->GetKeyframeHandler()
660   Записывает в FooterCustomViewArgs.bAllowGlobalExtensions значение true
661   Записывает в FooterCustomViewArgs.ColumnSizeData значение MainPanel->GetDetailColumnSize()
663   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : FooterBuilder.GetDisallowedDetailsViewItems())
665     Вызывает FooterCustomViewArgs.ItemAllowList.Disallow(DetailsViewId.Get())
668   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : FooterBuilder.GetAllowedDetailsViewItems())
670     Вызывает FooterCustomViewArgs.ItemAllowList.Allow(DetailsViewId.Get())
673   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : FooterBuilder.GetCollapsedDetailsViewItems())
675     Вызывает FooterCustomViewArgs.ExpansionState.Add(DetailsViewId.Get(), ECustomDetailsViewExpansion::Collapsed)
678   Перебор — for (const TSharedRef<FCustomDetailsViewItemId>& DetailsViewId : FooterBuilder.GetExpandedDetailsViewItems())
680     Вызывает FooterCustomViewArgs.ExpansionState.Add(DetailsViewId.Get(), ECustomDetailsViewExpansion::SelfAndChildrenExpanded)
683   Объявляет — const FOperatorStackEditorItem* DetailViewItem = FooterBuilder.GetDetailsViewItem().IsValid() ? FooterBuilder.GetDetailsViewItem().Get() : CustomizeItem.Get();
687   Записывает в FooterDetailsView значение CreateDetailsView(FooterCustomViewArgs, *DetailViewItem)
689   Возвращает FooterDetailsView
692 Возвращает nullptr
```

<a id="sym-888690"></a>

## SOperatorStackEditorStack::GenerateMenuWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 695 · function

```
TSharedRef<SWidget> SOperatorStackEditorStack::GenerateMenuWidget(FName InMenuName) const
```

AST · строки 695–706

```
697 Объявляет — UOperatorStackEditorMenuContext* const MenuContext = NewObject<UOperatorStackEditorMenuContext>();
699 Вызывает MenuContext->SetContext(GetContext())
700 Вызывает MenuContext->SetItem(CustomizeItem)
702 Объявляет — const TSharedPtr<FExtender> MenuExtender;
703 Объявляет — const FToolMenuContext ToolMenuContext(CommandList, MenuExtender, MenuContext);
705 Возвращает UToolMenus::Get()->GenerateWidget(InMenuName, ToolMenuContext)
```

<a id="sym-888691"></a>

## SOperatorStackEditorStack::GetHeaderVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 708 · function

```
EVisibility SOperatorStackEditorStack::GetHeaderVisibility() const
```

AST · строки 708–711

```
710 Возвращает !bHiddenByFilter ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-888692"></a>

## SOperatorStackEditorStack::GetBodyVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 713 · function

```
EVisibility SOperatorStackEditorStack::GetBodyVisibility() const
```

AST · строки 713–716

```
715 Возвращает !bHiddenByFilter && bHeaderExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-888693"></a>

## SOperatorStackEditorStack::GetFooterVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 718 · function

```
EVisibility SOperatorStackEditorStack::GetFooterVisibility() const
```

AST · строки 718–721

```
720 Возвращает !bHiddenByFilter && bHeaderExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-888694"></a>

## SOperatorStackEditorStack::GetMessageBoxVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 723 · function

```
EVisibility SOperatorStackEditorStack::GetMessageBoxVisibility() const
```

AST · строки 723–740

```
725 Объявляет — const EOperatorStackEditorMessageType MessageType = MessageBoxType.Get(EOperatorStackEditorMessageType::None);
727 Если (MessageType == EOperatorStackEditorMessageType::None)
729   Возвращает EVisibility::Collapsed
732 Объявляет — const FText MessageText = MessageBoxText.Get(FText::GetEmpty());
734 Если (MessageText.IsEmpty())
736   Возвращает EVisibility::Collapsed
739 Возвращает EVisibility::Visible
```

<a id="sym-888695"></a>

## SOperatorStackEditorStack::GetMessageBoxBackgroundColor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 742 · function

```
FLinearColor SOperatorStackEditorStack::GetMessageBoxBackgroundColor() const
```

AST · строки 742–745

```
744 Возвращает MessageBoxColors.FindRef(MessageBoxType.Get(EOperatorStackEditorMessageType::None))
```

<a id="sym-888696"></a>

## SOperatorStackEditorStack::GetMessageBoxIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 747 · function

```
const FSlateBrush * SOperatorStackEditorStack::GetMessageBoxIcon() const
```

AST · строки 747–750

```
749 Возвращает MessageBoxIcons.FindRef(MessageBoxType.Get(EOperatorStackEditorMessageType::None))
```

<a id="sym-888697"></a>

## SOperatorStackEditorStack::GetMessageBoxIconVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 752 · function

```
EVisibility SOperatorStackEditorStack::GetMessageBoxIconVisibility() const
```

AST · строки 752–755

```
754 Возвращает GetMessageBoxIcon() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-888698"></a>

## SOperatorStackEditorStack::RequestSearchAsync

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 757 · function

```
void SOperatorStackEditorStack::RequestSearchAsync() const
```

AST · строки 757–766

```
759 Если (const TSharedPtr<SOperatorStackEditorPanel> MainPanel = GetMainPanel())
761   Если (SearchBox.IsValid())
763     Вызывает MainPanel->FilterItemsAsync(SearchBox->GetText())
```

<a id="sym-888699"></a>

## SOperatorStackEditorStack::OnSearchTextChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 768 · function

```
void SOperatorStackEditorStack::OnSearchTextChanged(const FText & InSearchText)
```

Передаёт управление RequestSearchAsync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает RequestSearchAsync()
```

<a id="sym-888700"></a>

## SOperatorStackEditorStack::FilterItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 773 · function

```
void SOperatorStackEditorStack::FilterItems(const FText & InText)
```

AST · строки 773–795

```
775 Если (!SearchBox.IsValid())
777   Завершает вызов без значения
780 Если (!SearchBox->GetText().EqualTo(InText))
782   Вызывает SearchBox->SetText(InText)
785 Объявляет — const TSet<FString> SearchOR = SearchedKeywords;
786 Объявляет — TSet<FString> SearchAND;
788 Объявляет — const FString FilterString = InText.ToString();
789 Если (!FilterString.IsEmpty())
791   Вызывает SearchAND.Add(FilterString)
794 Вызывает HandleRecursiveSearch(SearchOR, SearchAND)
```

<a id="sym-888701"></a>

## SOperatorStackEditorStack::OnSearchTextCommitted

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 797 · function

```
void SOperatorStackEditorStack::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

AST · строки 797–806

```
799 Если (InCommitType == ETextCommit::OnCleared)
801   Объявляет — const FText& EmptyText = FText::GetEmpty();
802   Вызывает SearchBox->SetText(EmptyText)
803   Вызывает OnSearchTextChanged(EmptyText)
804   Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
```

<a id="sym-888702"></a>

## SOperatorStackEditorStack::OnSearchPinnedKeyword

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 808 · function

```
void SOperatorStackEditorStack::OnSearchPinnedKeyword(ECheckBoxState InCheckState,FString InPinnedKeyword)
```

AST · строки 808–820

```
810 Если (InCheckState == ECheckBoxState::Checked)
812   Вызывает SearchedKeywords.Add(InPinnedKeyword)
814 Иначе
814   Если (InCheckState == ECheckBoxState::Unchecked)
816     Вызывает SearchedKeywords.Remove(InPinnedKeyword)
819 Вызывает RequestSearchAsync()
```

<a id="sym-888703"></a>

## SOperatorStackEditorStack::MatchSearch

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 822 · function

```
bool SOperatorStackEditorStack::MatchSearch(const TSet<FString> & InSearchedKeywordsOR,const TSet<FString> & InSearchedKeywordsAND) const
```

AST · строки 822–897

```
824 Если (InSearchedKeywordsOR.IsEmpty() && InSearchedKeywordsAND.IsEmpty())
826   Возвращает true
831 Объявляет — bool bSearchMatched = false;
832 Если (!InSearchedKeywordsOR.IsEmpty())
834   Записывает в bSearchMatched значение !SearchableKeywords.Intersect(InSearchedKeywordsOR).IsEmpty()
837 Если (!InSearchedKeywordsAND.IsEmpty())
839   Записывает в bSearchMatched значение SearchableKeywords.Includes(InSearchedKeywordsAND)
842 Если (bSearchMatched)
844   Возвращает true
849 Объявляет — bool bORSearchMatched = false;
850 Перебор — for (const FString& SearchedKeyword : InSearchedKeywordsOR)
852   Перебор — for (const FString& Keyword : SearchableKeywords)
854     Если (Keyword.Find(SearchedKeyword, ESearchCase::IgnoreCase, ESearchDir::FromStart) != INDEX_NONE)
856       Записывает в bORSearchMatched значение true
857       Выходит из ближайшего цикла или switch — break;
861   Если (bORSearchMatched)
863     Выходит из ближайшего цикла или switch — break;
867 Если (InSearchedKeywordsOR.IsEmpty())
869   Записывает в bORSearchMatched значение true
873 Объявляет — bool bANDSearchMatched = false;
874 Перебор — for (const FString& SearchedKeyword : InSearchedKeywordsAND)
876   Перебор — for (const FString& Keyword : SearchableKeywords)
878     Если (Keyword.Find(SearchedKeyword, ESearchCase::IgnoreCase, ESearchDir::FromStart) != INDEX_NONE)
880       Записывает в bANDSearchMatched значение true
881       Выходит из ближайшего цикла или switch — break;
885   Если (!bANDSearchMatched)
887     Выходит из ближайшего цикла или switch — break;
891 Если (InSearchedKeywordsAND.IsEmpty())
893   Записывает в bANDSearchMatched значение true
896 Возвращает bORSearchMatched && bANDSearchMatched
```

<a id="sym-888704"></a>

## SOperatorStackEditorStack::HandleRecursiveSearch

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 899 · function

```
bool SOperatorStackEditorStack::HandleRecursiveSearch(const TSet<FString> & InSearchedKeywords_OR,const TSet<FString> & InSearchedKeywords_AND)
```

AST · строки 899–940

```
901 Объявляет — bool bMatchSearch = false;
903 Перебор — for (const TSharedPtr<SOperatorStackEditorStack>& ItemWidget : ItemsWidgets)
905   Если (ItemWidget.IsValid())
907     Если (ItemWidget->HandleRecursiveSearch(InSearchedKeywords_OR, InSearchedKeywords_AND))
909       Записывает в bMatchSearch значение true
915 Если (CustomizeItem.IsValid() && CustomizeItem->HasValue())
918   Объявляет — bool bRowFound = false;
920   Если (BodyDetailsView)
922     Обновляет bRowFound операцией |= с BodyDetailsView->FilterItems(InSearchedKeywords_AND.Array())
925   Если (FooterDetailsView)
927     Обновляет bRowFound операцией |= с FooterDetailsView->FilterItems(InSearchedKeywords_AND.Array())
930   Если (!InSearchedKeywords_AND.IsEmpty())
932     Обновляет bMatchSearch операцией |= с bRowFound
935   Обновляет bMatchSearch операцией |= с MatchSearch(InSearchedKeywords_OR, InSearchedKeywords_AND)
936   Записывает в bHiddenByFilter значение !bMatchSearch
939 Возвращает bMatchSearch
```

<a id="sym-888705"></a>

## SOperatorStackEditorStack::GenerateStackWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 942 · function

```
TSharedRef<SWidget> SOperatorStackEditorStack::GenerateStackWidget()
```

AST · строки 942–1026

```
944 Объявляет — const TSharedRef<SVerticalBox> StackWidget = SNew(SVerticalBox);
946 Объявляет — const TSharedPtr<SWidget> HeaderWidget = GenerateHeaderWidget();
947 Объявляет — const TSharedPtr<SWidget> BodyWidget = GenerateBodyWidget();
948 Объявляет — const TSharedPtr<SWidget> FooterWidget = GenerateFooterWidget();
950 Если (HeaderWidget.IsValid())
952   Операция — StackWidget->AddSlot() .AutoHeight() [ HeaderWidget.ToSharedRef() ]
959 Если (BodyWidget.IsValid())
961   Операция — StackWidget->AddSlot() .FillHeight(1.f) [ SNew(SBox) .Padding(0.f) .Visibility(this, &SOperatorStackEditorStack::GetBodyVisibility) [ BodyWidget.ToSharedRef() ] ]
973 Если (FooterWidget.IsValid())
975   Операция — StackWidget->AddSlot() .AutoHeight() [ SNew(SBox) .Visibility(this, &SOperatorStackEditorStack::GetFooterVisibility) [ FooterWidget.ToSharedRef() ] ]
987 Если (CustomizeItem.IsValid() && Items.IsEmpty())
989   Возвращает SNew(SHorizontalBox) .Visibility(this, &SOperatorStackEditorStack::GetHeaderVisibility) + SHorizontalBox::Slot() .Padding(0.f) .AutoWidth() [ SNew(SSeparator) .Visibility(BorderColor == FLinearColor::Transparent ? EVisibility::Collapsed : EVisibility::Visible) .ColorAndOpacity(BorderColor) .SeparatorImage(FAppStyle::GetBrush("ThinLine.Horizontal")) .Thickness(3.0f) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() .Padding(0.f) .FillWidth(1.f) [ SNew(SBox) .Padding(2.f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FOperatorStackEditorStyle::Get().GetColor("ForegroundColor")) ] + SOverlay::Slot() [ StackWidget ] ] ]
1025 Возвращает StackWidget
```

<a id="sym-888706"></a>

## SOperatorStackEditorStack::OnHeaderExpansionChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 1028 · function

```
void SOperatorStackEditorStack::OnHeaderExpansionChanged(bool bInExpansion)
```

AST · строки 1028–1039

```
1030 Записывает в bHeaderExpanded значение bInExpansion
1032 Если (const TSharedPtr<SOperatorStackEditorPanel> MainPanel = GetMainPanel())
1034   Если (CustomizeItem.IsValid())
1036     Вызывает MainPanel->SaveItemExpansionState(CustomizeItem->GetHash(), bHeaderExpanded)
```

<a id="sym-888707"></a>

## SOperatorStackEditorStack::OnSelectionChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 1041 · function

```
void SOperatorStackEditorStack::OnSelectionChanged(FOperatorStackEditorItemPtr InItem,ESelectInfo::Type InSelect) const
```

AST · строки 1041–1047

```
1043 Если (InSelect != ESelectInfo::Direct && !IsSelectableRow(InItem))
1045   Вызывает ItemsListView->SetItemSelection(InItem, false)
```

<a id="sym-888708"></a>

## SOperatorStackEditorStack::OnKeyDownHandler

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 1049 · function

```
FReply SOperatorStackEditorStack::OnKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1049–1079

```
1051 Объявляет — bool bProcessed = false;
1053 Если (ItemsListView.IsValid() && ItemsListView->GetNumItemsSelected() > 0)
1055   Перебор — for (FOperatorStackEditorItemPtr Item : ItemsListView->GetSelectedItems())
1057     Объявляет — const int32 Idx = Items.Find(Item);
1059     Если (Idx != INDEX_NONE && ItemsWidgets.IsValidIndex(Idx))
1061       Если (ItemsWidgets[Idx]->CommandList.IsValid())
1063         Записывает в bProcessed значение ItemsWidgets[Idx]->CommandList->ProcessCommandBindings(InKeyEvent)
1068 Иначе
1068   Если (CustomizeItem.IsValid() && CommandList.IsValid())
1070     Записывает в bProcessed значение CommandList->ProcessCommandBindings(InKeyEvent)
1073 Если (bProcessed)
1075   Возвращает FReply::Handled()
1078 Возвращает FReply::Unhandled()
```

<a id="sym-888709"></a>

## SOperatorStackEditorStack::OnHeaderMouseButtonDown

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 1081 · function

```
FReply SOperatorStackEditorStack::OnHeaderMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1081–1101

```
1084 Если (CustomizeItem.IsValid() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1086   Если (UToolMenus::Get()->IsMenuRegistered(ContextMenuName))
1088     Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), GenerateMenuWidget(ContextMenuName), MouseEvent.GetLastScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
1096     Возвращает FReply::Handled()
1100 Возвращает FReply::Unhandled()
```

<a id="sym-888710"></a>

## SOperatorStackEditorStack::IsSelectableRow

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 1103 · function

```
bool SOperatorStackEditorStack::IsSelectableRow(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 1103–1114

```
1105 Если (InItem.IsValid())
1107   Если (UOperatorStackEditorStackCustomization* StackCustomization = GetStackCustomization())
1109     Возвращает StackCustomization->OnIsItemSelectable(InItem)
1113 Возвращает false
```

<a id="sym-888711"></a>

## SOperatorStackEditorStack::CreateDetailsView

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.cpp, строка 1116 · function

```
TSharedRef<ICustomDetailsView> SOperatorStackEditorStack::CreateDetailsView(const FCustomDetailsViewArgs & InArgs,const FOperatorStackEditorItem & InItem)
```

AST с фрагментами · строки 1116–1143

```
1118 Объявляет — TSharedRef<ICustomDetailsView> CustomDetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(InArgs);
1120 Если (InItem.GetValueType().GetTypeEnum() == EOperatorStackEditorItemType::Object)
1122   Если (InItem.GetValueCount() == 1)
1124     Объявляет — UObject* Object = InItem.Get<UObject>(0);
1125     Вызывает CustomDetailsView->SetObject(Object)
1127   Иначе
1129     Объявляет — const TArray<UObject*> Objects = InItem.GetAsArray<UObject>();
1130     Вызывает CustomDetailsView->SetObjects(Objects)
1133 Иначе
1133   Если (InItem.GetValueType().GetTypeEnum() == EOperatorStackEditorItemType::Struct)
1136     Вызывает check(InItem.GetValueCount() == 1)
1138     Объявляет — const FOperatorStackEditorStructItem* Item = static_cast<const FOperatorStackEditorStructItem*>(&InItem);
1139     Вызывает CustomDetailsView->SetStruct(Item->GetStructOnScope())
1142 Возвращает CustomDetailsView
```

<a id="sym-888712"></a>

## SOperatorStackEditorStack::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 33 · function

```
SOperatorStackEditorStack::SLATE_BEGIN_ARGS(SOperatorStackEditorStack)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-888713"></a>

## SOperatorStackEditorStack::SLATE_END_ARGS

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 34 · prototype

```
SOperatorStackEditorStack::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-888714"></a>

## SOperatorStackEditorStack::GetStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 41 · function

```
UOperatorStackEditorStackCustomization * SOperatorStackEditorStack::GetStackCustomization() const
```

Возвращает результат StackCustomizationWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает StackCustomizationWeak.Get()
```

<a id="sym-888715"></a>

## SOperatorStackEditorStack::GetMainPanel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 46 · function

```
TSharedPtr<SOperatorStackEditorPanel> SOperatorStackEditorStack::GetMainPanel() const
```

Возвращает результат MainPanelWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает MainPanelWeak.Pin()
```

<a id="sym-888716"></a>

## SOperatorStackEditorStack::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 51 · prototype

```
FOperatorStackEditorContextPtr SOperatorStackEditorStack::GetContext() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888683)

<a id="sym-888717"></a>

## SOperatorStackEditorStack::FilterItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 54 · prototype

```
void SOperatorStackEditorStack::FilterItems(const FText & InText)
```

[Разбор связанной реализации](symbols-0889.md#sym-888700)

Комментарий исходника

```
Apply a filter on all items
```

<a id="sym-888718"></a>

## SOperatorStackEditorStack::OnGenerateRow

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 57 · prototype

```
TSharedRef<ITableRow> SOperatorStackEditorStack::OnGenerateRow(FOperatorStackEditorItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0889.md#sym-888684)

<a id="sym-888719"></a>

## SOperatorStackEditorStack::OnKeyDownHandler

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 60 · prototype

```
FReply SOperatorStackEditorStack::OnKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0889.md#sym-888708)

Комментарий исходника

```
Key down handler for list
```

<a id="sym-888720"></a>

## SOperatorStackEditorStack::OnHeaderMouseButtonDown

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 63 · prototype

```
FReply SOperatorStackEditorStack::OnHeaderMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0889.md#sym-888709)

Комментарий исходника

```
Mouse event for header
```

<a id="sym-888721"></a>

## SOperatorStackEditorStack::OnHeaderExpansionChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 66 · prototype

```
void SOperatorStackEditorStack::OnHeaderExpansionChanged(bool bInExpansion)
```

[Разбор связанной реализации](symbols-0889.md#sym-888706)

Комментарий исходника

```
Header expansion state changed
```

<a id="sym-888722"></a>

## SOperatorStackEditorStack::OnSelectionChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 69 · prototype

```
void SOperatorStackEditorStack::OnSelectionChanged(FOperatorStackEditorItemPtr InItem,ESelectInfo::Type InSelect) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888707)

Комментарий исходника

```
List selection changed
```

<a id="sym-888723"></a>

## SOperatorStackEditorStack::IsSelectableRow

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 72 · prototype

```
bool SOperatorStackEditorStack::IsSelectableRow(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888710)

Комментарий исходника

```
Is this item selectable in the list view
```

<a id="sym-888724"></a>

## SOperatorStackEditorStack::GenerateStackWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 75 · prototype

```
TSharedRef<SWidget> SOperatorStackEditorStack::GenerateStackWidget()
```

[Разбор связанной реализации](symbols-0889.md#sym-888705)

Комментарий исходника

```
A stack widget consists of a header, body and footer
```

<a id="sym-888725"></a>

## SOperatorStackEditorStack::GenerateHeaderWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 77 · prototype

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateHeaderWidget()
```

[Разбор связанной реализации](symbols-0889.md#sym-888685)

<a id="sym-888726"></a>

## SOperatorStackEditorStack::GenerateBodyWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 78 · prototype

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateBodyWidget()
```

[Разбор связанной реализации](symbols-0889.md#sym-888687)

<a id="sym-888727"></a>

## SOperatorStackEditorStack::GenerateFooterWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 79 · prototype

```
TSharedPtr<SWidget> SOperatorStackEditorStack::GenerateFooterWidget()
```

[Разбор связанной реализации](symbols-0889.md#sym-888689)

<a id="sym-888728"></a>

## SOperatorStackEditorStack::GenerateMenuWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 82 · prototype

```
TSharedRef<SWidget> SOperatorStackEditorStack::GenerateMenuWidget(FName InMenuName) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888690)

Комментарий исходника

```
Generate this named menu widget for this context
```

<a id="sym-888729"></a>

## SOperatorStackEditorStack::GetHeaderVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 84 · prototype

```
EVisibility SOperatorStackEditorStack::GetHeaderVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888691)

<a id="sym-888730"></a>

## SOperatorStackEditorStack::GetBodyVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 85 · prototype

```
EVisibility SOperatorStackEditorStack::GetBodyVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888692)

<a id="sym-888731"></a>

## SOperatorStackEditorStack::GetFooterVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 86 · prototype

```
EVisibility SOperatorStackEditorStack::GetFooterVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888693)

<a id="sym-888732"></a>

## SOperatorStackEditorStack::GetMessageBoxVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 88 · prototype

```
EVisibility SOperatorStackEditorStack::GetMessageBoxVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888694)

<a id="sym-888733"></a>

## SOperatorStackEditorStack::GetMessageBoxBackgroundColor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 89 · prototype

```
FLinearColor SOperatorStackEditorStack::GetMessageBoxBackgroundColor() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888695)

<a id="sym-888734"></a>

## SOperatorStackEditorStack::GetMessageBoxIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 90 · prototype

```
const FSlateBrush * SOperatorStackEditorStack::GetMessageBoxIcon() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888696)

<a id="sym-888735"></a>

## SOperatorStackEditorStack::GetMessageBoxIconVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 91 · prototype

```
EVisibility SOperatorStackEditorStack::GetMessageBoxIconVisibility() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888697)

<a id="sym-888736"></a>

## SOperatorStackEditorStack::CreateDetailsView

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 150 · prototype

```
TSharedRef<ICustomDetailsView> SOperatorStackEditorStack::CreateDetailsView(const FCustomDetailsViewArgs & InArgs,const FOperatorStackEditorItem & InItem)
```

[Разбор связанной реализации](symbols-0889.md#sym-888711)

<a id="sym-888737"></a>

## SOperatorStackEditorStack::OnSearchTextChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 152 · prototype

```
void SOperatorStackEditorStack::OnSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0889.md#sym-888699)

<a id="sym-888738"></a>

## SOperatorStackEditorStack::OnSearchTextCommitted

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 153 · prototype

```
void SOperatorStackEditorStack::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0889.md#sym-888701)

<a id="sym-888739"></a>

## SOperatorStackEditorStack::OnSearchPinnedKeyword

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 154 · prototype

```
void SOperatorStackEditorStack::OnSearchPinnedKeyword(ECheckBoxState InCheckState,FString InPinnedKeyword)
```

[Разбор связанной реализации](symbols-0889.md#sym-888702)

<a id="sym-888740"></a>

## SOperatorStackEditorStack::RequestSearchAsync

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 157 · prototype

```
void SOperatorStackEditorStack::RequestSearchAsync() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888698)

Комментарий исходника

```
Request an async search on the main panel
```

<a id="sym-888741"></a>

## SOperatorStackEditorStack::HandleRecursiveSearch

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 160 · prototype

```
bool SOperatorStackEditorStack::HandleRecursiveSearch(const TSet<FString> & InSearchedKeywords_OR,const TSet<FString> & InSearchedKeywords_AND)
```

[Разбор связанной реализации](symbols-0889.md#sym-888704)

Комментарий исходника

```
Handles search in a recursive way, hiding items that do not match keywords
```

<a id="sym-888742"></a>

## SOperatorStackEditorStack::MatchSearch

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackEditorStack.h, строка 163 · prototype

```
bool SOperatorStackEditorStack::MatchSearch(const TSet<FString> & InSearchedKeywordsOR,const TSet<FString> & InSearchedKeywordsAND) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888703)

Комментарий исходника

```
Returns true when this item matches the keywords
```

<a id="sym-888743"></a>

## SOperatorStackExpanderButton::Construct

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.cpp, строка 8 · function

```
void SOperatorStackExpanderButton::Construct(const FArguments & InArgs)
```

AST · строки 8–45

```
10 Записывает в bIsItemExpanded значение InArgs._StartsExpanded
12 Записывает в CollapsedButtonIcon значение InArgs._CollapsedButtonIcon
13 Записывает в ExpandedButtonIcon значение InArgs._ExpandedButtonIcon
14 Записывает в CollapsedHoveredButtonIcon значение InArgs._CollapsedHoveredButtonIcon
15 Записывает в ExpandedHoveredButtonIcon значение InArgs._ExpandedHoveredButtonIcon
17 Если (InArgs._OnExpansionStateChanged.IsBound())
19   Записывает в OnExpansionStateChangedEvent значение InArgs._OnExpansionStateChanged
22 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(12) .MaxDesiredHeight(12) [ SAssignNew(ExpanderButton, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &SOperatorStackExpanderButton::OnExpanderButtonClicked) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(this, &SOperatorStackExpanderButton::GetExpanderIcon) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ]
44 Вызывает BroadcastExpansion()
```

<a id="sym-888744"></a>

## SOperatorStackExpanderButton::GetExpanderIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.cpp, строка 47 · function

```
const FSlateBrush * SOperatorStackExpanderButton::GetExpanderIcon() const
```

AST · строки 47–65

```
49 Если (bIsItemExpanded)
51   Если (ExpanderButton->IsHovered())
53     Возвращает ExpandedHoveredButtonIcon
56   Возвращает ExpandedButtonIcon
59 Если (ExpanderButton->IsHovered())
61   Возвращает CollapsedHoveredButtonIcon
64 Возвращает CollapsedButtonIcon
```

<a id="sym-888745"></a>

## SOperatorStackExpanderButton::OnExpanderButtonClicked

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.cpp, строка 67 · function

```
FReply SOperatorStackExpanderButton::OnExpanderButtonClicked()
```

AST · строки 67–72

```
69 Вызывает ToggleExpansion()
71 Возвращает FReply::Handled()
```

<a id="sym-888746"></a>

## SOperatorStackExpanderButton::BroadcastExpansion

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.cpp, строка 74 · function

```
void SOperatorStackExpanderButton::BroadcastExpansion() const
```

AST · строки 74–80

```
76 Если (OnExpansionStateChangedEvent.IsBound())
78   Вызывает OnExpansionStateChangedEvent.Execute(bIsItemExpanded)
```

<a id="sym-888747"></a>

## SOperatorStackExpanderButton::ToggleExpansion

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.cpp, строка 82 · function

```
void SOperatorStackExpanderButton::ToggleExpansion()
```

AST · строки 82–87

```
84 Записывает в bIsItemExpanded значение !bIsItemExpanded
86 Вызывает BroadcastExpansion()
```

<a id="sym-888748"></a>

## SOperatorStackExpanderButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.h, строка 19 · function

```
SOperatorStackExpanderButton::SLATE_BEGIN_ARGS(SOperatorStackExpanderButton)
```

AST · строки 19–25

```
20 Инициализирует — : _StartsExpanded(true) , _CollapsedButtonIcon(FAppStyle::Get().GetBrush(TEXT("TreeArrow_Collapsed"))) , _ExpandedButtonIcon(FAppStyle::Get().GetBrush(TEXT("TreeArrow_Expanded"))) , _CollapsedHoveredButtonIcon(FAppStyle::Get().GetBrush(TEXT("TreeArrow_Collapsed_Hovered"))) , _ExpandedHoveredButtonIcon(FAppStyle::Get().GetBrush(TEXT("TreeArrow_Expanded_Hovered")))
25 Пустое тело функции.
```

<a id="sym-888749"></a>

## SOperatorStackExpanderButton::SLATE_ARGUMENT

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.h, строка 27 · prototype

```
SOperatorStackExpanderButton::SLATE_ARGUMENT(bool,StartsExpanded)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Are we expanded by default
```

<a id="sym-888750"></a>

## SOperatorStackExpanderButton::GetExpanderIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.h, строка 40 · prototype

```
const FSlateBrush * SOperatorStackExpanderButton::GetExpanderIcon() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888744)

<a id="sym-888751"></a>

## SOperatorStackExpanderButton::OnExpanderButtonClicked

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.h, строка 41 · prototype

```
FReply SOperatorStackExpanderButton::OnExpanderButtonClicked()
```

[Разбор связанной реализации](symbols-0889.md#sym-888745)

<a id="sym-888752"></a>

## SOperatorStackExpanderButton::BroadcastExpansion

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.h, строка 43 · prototype

```
void SOperatorStackExpanderButton::BroadcastExpansion() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888746)

<a id="sym-888753"></a>

## SOperatorStackExpanderButton::ToggleExpansion

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/SOperatorStackExpanderButton.h, строка 44 · prototype

```
void SOperatorStackExpanderButton::ToggleExpansion()
```

[Разбор связанной реализации](symbols-0889.md#sym-888747)

<a id="sym-888754"></a>

## SOperatorStackEditorStackRow::Construct

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.cpp, строка 11 · function

```
void SOperatorStackEditorStackRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<SOperatorStackEditorStack> & InOuterStack,const FOperatorStackEditorItemPtr & InCustomizeItem)
```

AST · строки 11–66

```
16 Записывает в OuterStackWeak значение InOuterStack
18 Вызывает check(InOuterStack->GetStackCustomization())
20 Объявляет — UOperatorStackEditorStackCustomization* Customization = InOuterStack->GetStackCustomization();
21 Объявляет — TSharedPtr<SOperatorStackEditorPanel> MainPanel = InOuterStack->MainPanelWeak.Pin();
23 Записывает в InnerStack значение SNew(SOperatorStackEditorStack, MainPanel, Customization, InCustomizeItem)
25 Вызывает InOuterStack->ItemsWidgets.Add(InnerStack)
27 Операция — ChildSlot [ SNew(SVerticalBox) .Visibility(InnerStack.Get(), &SOperatorStackEditorStack::GetVisibility) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .ColorAndOpacity(FOperatorStackEditorStyle::Get().GetColor("BackgroundColor")) .SeparatorImage(FAppStyle::GetBrush("ThinLine.Horizontal")) .Thickness(SOperatorStackEditorStack::Padding) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() .FillHeight(1.f) [ InnerStack.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .ColorAndOpacity(FOperatorStackEditorStyle::Get().GetColor("BackgroundColor")) .SeparatorImage(FAppStyle::GetBrush("ThinLine.Horizontal")) .Thickness(SOperatorStackEditorStack::Padding) .Orientation(EOrientation::Orient_Horizontal) ] ]
56 Вызывает STableRow<FOperatorStackEditorItemPtr>::ConstructInternal( STableRow<FOperatorStackEditorItemPtr>::FArguments() .ShowSelection(true) .OnDragDetected(this, &SOperatorStackEditorStackRow::OnStackDragDetected) .OnCanAcceptDrop(this, &SOperatorStackEditorStackRow::OnStackCanAcceptDrop) .OnDrop(this, &SOperatorStackEditorStackRow::OnStackDrop), InOwnerTableView )
65 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SOperatorStackEditorStackRow::GetBorder))
```

<a id="sym-888755"></a>

## SOperatorStackEditorStackRow::OnStackDragDetected

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.cpp, строка 68 · function

```
FReply SOperatorStackEditorStackRow::OnStackDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointer) const
```

AST · строки 68–93

```
70 Объявляет — const TSharedPtr<SOperatorStackEditorStack> OuterStack = OuterStackWeak.Pin();
72 Если (OuterStack.IsValid() && OuterStack->ItemsListView.IsValid() && OuterStack->ItemsListView->GetNumItemsSelected() > 0)
74   Объявляет — UOperatorStackEditorStackCustomization* Customization = OuterStack->GetStackCustomization();
75   Объявляет — TArray<TSharedPtr<FOperatorStackEditorItem>> SelectedItems;
77   Перебор — for (FOperatorStackEditorItemPtr SelectedItem : OuterStack->ItemsListView->GetSelectedItems())
79     Если (SelectedItem.IsValid() && Customization->OnIsItemDraggable(SelectedItem))
81       Вызывает SelectedItems.Add(SelectedItem)
85   Если (!SelectedItems.IsEmpty())
87     Объявляет — const TSharedRef<FOperatorStackEditorDragDropOp> StackDragDropOp = FOperatorStackEditorDragDropOp::New(SelectedItems);
88     Возвращает FReply::Handled().BeginDragDrop(StackDragDropOp)
92 Возвращает FReply::Unhandled()
```

<a id="sym-888756"></a>

## SOperatorStackEditorStackRow::OnStackCanAcceptDrop

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.cpp, строка 95 · function

```
TOptional<EItemDropZone> SOperatorStackEditorStackRow::OnStackCanAcceptDrop(const FDragDropEvent & InDropEvent,EItemDropZone InZone,FOperatorStackEditorItemPtr InZoneItem) const
```

AST · строки 95–113

```
99 Если (const TSharedPtr<FOperatorStackEditorDragDropOp> StackDragDropOp = InDropEvent.GetOperationAs<FOperatorStackEditorDragDropOp>())
101   Если (InnerStack.IsValid())
103     Объявляет — UOperatorStackEditorStackCustomization* StackCustomization = InnerStack->GetStackCustomization();
105     Объявляет — TOptional<EItemDropZone> DropZone = StackCustomization->OnItemCanAcceptDrop(StackDragDropOp->GetDraggedItems(), InZoneItem, InZone);
106     Вызывает StackDragDropOp->SetDropZone(DropZone)
108     Возвращает DropZone
112 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-888757"></a>

## SOperatorStackEditorStackRow::OnStackDrop

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.cpp, строка 115 · function

```
FReply SOperatorStackEditorStackRow::OnStackDrop(FDragDropEvent const & InEvent) const
```

AST · строки 115–131

```
117 Если (const TSharedPtr<FOperatorStackEditorDragDropOp> StackDragDropOp = InEvent.GetOperationAs<FOperatorStackEditorDragDropOp>())
119   Объявляет — const TOptional<EItemDropZone> DropZone = StackDragDropOp->GetDropZone();
121   Если (InnerStack.IsValid() && DropZone.IsSet())
123     Объявляет — UOperatorStackEditorStackCustomization* StackCustomization = InnerStack->GetStackCustomization();
124     Объявляет — const FOperatorStackEditorItemPtr ZoneItem = InnerStack->CustomizeItem;
126     Вызывает StackCustomization->OnDropItem(StackDragDropOp->GetDraggedItems(), ZoneItem, DropZone.GetValue())
130 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-888758"></a>

## SOperatorStackEditorStackRow::OnPaintDropIndicator

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.cpp, строка 133 · function

```
int32 SOperatorStackEditorStackRow::OnPaintDropIndicator(EItemDropZone InZone,const FPaintArgs & InPaintArgs,const FGeometry & InGeometry,const FSlateRect & InSlateRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 133–156

```
135 Если (const TSharedPtr<FDragDropOperation> DragDropOperation = FSlateApplication::Get().GetDragDroppingContent())
137   Если (DragDropOperation->IsOfType<FOperatorStackEditorDragDropOp>())
139     Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(InZone);
141     Объявляет — constexpr float OffsetX = 10.0f;
142     Объявляет — const FVector2D Offset(OffsetX * GetIndentLevel(), 0.f);
143     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, InLayerId++, InGeometry.ToPaintGeometry(FVector2D(InGeometry.GetLocalSize() - Offset), FSlateLayoutTransform(Offset)), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
155 Возвращает InLayerId
```

<a id="sym-888759"></a>

## SOperatorStackEditorStackRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 16 · function

```
SOperatorStackEditorStackRow::SLATE_BEGIN_ARGS(SOperatorStackEditorStackRow)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-888760"></a>

## SOperatorStackEditorStackRow::SLATE_END_ARGS

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 17 · prototype

```
SOperatorStackEditorStackRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-888761"></a>

## SOperatorStackEditorStackRow::GetInnerStack

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 24 · function

```
TSharedPtr<SOperatorStackEditorStack> SOperatorStackEditorStackRow::GetInnerStack() const
```

AST · строки 24–27

```
26 Возвращает InnerStack
```

<a id="sym-888762"></a>

## SOperatorStackEditorStackRow::OnStackDragDetected

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 31 · prototype

```
FReply SOperatorStackEditorStackRow::OnStackDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointer) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888755)

Комментарий исходника

```
When starting a stack drag operation
```

<a id="sym-888763"></a>

## SOperatorStackEditorStackRow::OnStackCanAcceptDrop

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 34 · prototype

```
TOptional<EItemDropZone> SOperatorStackEditorStackRow::OnStackCanAcceptDrop(const FDragDropEvent & InDropEvent,EItemDropZone InZone,FOperatorStackEditorItemPtr InZoneItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888756)

Комментарий исходника

```
Whether we allow or disallow drop
```

<a id="sym-888764"></a>

## SOperatorStackEditorStackRow::OnStackDrop

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 37 · prototype

```
FReply SOperatorStackEditorStackRow::OnStackDrop(FDragDropEvent const & InEvent) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888757)

Комментарий исходника

```
When a drop event happens on an item
```

<a id="sym-888765"></a>

## SOperatorStackEditorStackRow::OnPaintDropIndicator

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/TableRows/SOperatorStackEditorStackRow.h, строка 40 · prototype

```
int32 SOperatorStackEditorStackRow::OnPaintDropIndicator(EItemDropZone InZone,const FPaintArgs & InPaintArgs,const FGeometry & InGeometry,const FSlateRect & InSlateRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888758)

Комментарий исходника

```
Draw indicator for drop
```

<a id="sym-888766"></a>

## FOperatorStackEditorTabInstance::FOperatorStackEditorTabInstance

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 24 · function

```
FOperatorStackEditorTabInstance::FOperatorStackEditorTabInstance(const TSharedRef<ILevelEditor> & InLevelEditor)
```

AST · строки 24–27

```
25 Инициализирует — : LevelEditorWeak(InLevelEditor)
26 Пустое тело функции.
```

<a id="sym-888767"></a>

## FOperatorStackEditorTabInstance::~FOperatorStackEditorTabInstance

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 29 · function

```
FOperatorStackEditorTabInstance::~FOperatorStackEditorTabInstance()
```

AST · строки 29–33

```
31 Вызывает UnbindDelegates()
32 Вызывает UnregisterTab()
```

<a id="sym-888768"></a>

## FOperatorStackEditorTabInstance::InvokeTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 35 · function

```
TSharedPtr<SDockTab> FOperatorStackEditorTabInstance::InvokeTab()
```

AST · строки 35–60

```
37 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
39 Если (!LevelEditor.IsValid())
41   Возвращает nullptr
44 Объявляет — const TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
46 Если (!TabManager.IsValid())
48   Возвращает nullptr
51 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(UOperatorStackEditorSubsystem::TabId);
53 Если (Tab.IsValid())
55   Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
56   Вызывает Tab->DrawAttention()
59 Возвращает Tab
```

<a id="sym-888769"></a>

## FOperatorStackEditorTabInstance::CloseTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 62 · function

```
bool FOperatorStackEditorTabInstance::CloseTab()
```

AST · строки 62–86

```
64 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
66 Если (!LevelEditor.IsValid())
68   Возвращает false
71 Объявляет — const TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
73 Если (!TabManager.IsValid())
75   Возвращает false
78 Объявляет — const TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(UOperatorStackEditorSubsystem::TabId);
80 Если (Tab.IsValid())
82   Возвращает Tab->RequestCloseTab()
85 Возвращает false
```

<a id="sym-888770"></a>

## FOperatorStackEditorTabInstance::RefreshTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 88 · function

```
bool FOperatorStackEditorTabInstance::RefreshTab(UObject * InContext,bool bInForce)
```

AST · строки 88–142

```
90 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
91 Если (!LevelEditor.IsValid())
93   Возвращает false
96 Объявляет — const UTypedElementSelectionSet* SelectionSet = LevelEditor->GetElementSelectionSet();
97 Если (!SelectionSet)
99   Возвращает false
102 Объявляет — const UWorld* ContextWorld = InContext->GetWorld();
103 Если (LevelEditor->GetWorld() != ContextWorld)
105   Возвращает false
108 Если (bInForce)
110   Вызывает OnSelectionSetChanged(SelectionSet, bInForce)
112 Иначе
114   Объявляет — const TSharedPtr<SOperatorStackEditorWidget> Widget = GetOperatorStackEditorWidget();
115   Если (!Widget.IsValid())
117     Возвращает false
120   Объявляет — const FOperatorStackEditorContextPtr Context = Widget->GetContext();
121   Если (!Context.IsValid())
123     Возвращает false
126   Объявляет — const AActor* ContextActor = InContext->GetTypedOuter<AActor>();
127   Если (!ContextActor)
129     Возвращает false
132   Объявляет — const TArray<UObject*> SelectedObjects = SelectionSet->GetSelectedObjects();
133   Если (!SelectedObjects.Contains(ContextActor) && !SelectedObjects.Contains(InContext))
135     Возвращает false
138   Вызывает Widget->RefreshContext()
141 Возвращает true
```

<a id="sym-888771"></a>

## FOperatorStackEditorTabInstance::FocusTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 144 · function

```
bool FOperatorStackEditorTabInstance::FocusTab(const UObject * InContext,FName InIdentifier)
```

AST · строки 144–168

```
146 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
147 Если (!LevelEditor.IsValid())
149   Возвращает false
152 Если (LevelEditor->GetWorld() != InContext->GetWorld())
154   Возвращает false
157 Вызывает InvokeTab()
159 Если (!InIdentifier.IsNone())
161   Если (const TSharedPtr<SOperatorStackEditorWidget> Widget = GetOperatorStackEditorWidget())
163     Вызывает Widget->SetActiveCustomization(InIdentifier)
167 Возвращает true
```

<a id="sym-888772"></a>

## FOperatorStackEditorTabInstance::GetOperatorStackEditorWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 170 · function

```
TSharedPtr<SOperatorStackEditorWidget> FOperatorStackEditorTabInstance::GetOperatorStackEditorWidget() const
```

AST · строки 170–185

```
172 Объявляет — TSharedPtr<SOperatorStackEditorWidget> Widget;
174 Если (WidgetIdentifier == INDEX_NONE)
176   Возвращает Widget
179 Если (UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get())
181   Записывает в Widget значение Subsystem->FindWidget(WidgetIdentifier)
184 Возвращает Widget
```

<a id="sym-888773"></a>

## FOperatorStackEditorTabInstance::RegisterTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 187 · function

```
bool FOperatorStackEditorTabInstance::RegisterTab()
```

AST · строки 187–231

```
189 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
191 Если (!LevelEditor.IsValid())
193   Возвращает false
196 Объявляет — const TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
198 Если (!TabManager.IsValid())
200   Возвращает false
203 Объявляет — static const FText DisplayNameText = LOCTEXT("OperatorStackTabName", "Operator Stack");
205 Объявляет — TSharedRef<FWorkspaceItem> Category = WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory();
208 Объявляет — constexpr auto GroupProjection = Projection(&TSharedRef<FWorkspaceItem>::Get, &FWorkspaceItem::GetFName);
209 Если (const TSharedRef<FWorkspaceItem>* RootGroup = Algo::FindBy(Category->GetChildItems(), FName("MotionDesignGroup"), GroupProjection))
211   Если (const TSharedRef<FWorkspaceItem>* ToolsGroup = Algo::FindBy((*RootGroup)->GetChildItems(), FName("MotionDesignToolsGroup"), GroupProjection))
213     Записывает в Category значение *ToolsGroup
217 Вызывает TabManager->RegisterTabSpawner( UOperatorStackEditorSubsystem::TabId, FOnSpawnTab::CreateSP(this, &FOperatorStackEditorTabInstance::OnSpawnTab) ) .SetDisplayNameAttribute(DisplayNameText) .SetDisplayName(DisplayNameText) .SetGroup(Category) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct"))
227 Вызывает UnbindDelegates()
228 Вызывает BindDelegates()
230 Возвращает true
```

<a id="sym-888774"></a>

## FOperatorStackEditorTabInstance::OnSpawnTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 233 · function

```
TSharedRef<SDockTab> FOperatorStackEditorTabInstance::OnSpawnTab(const FSpawnTabArgs & InArgs)
```

AST с фрагментами · строки 233–266

```
235 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
236 Объявляет — UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get();
238 Вызывает check(!!Subsystem)
239 Вызывает check(LevelEditor.IsValid())
241 Объявляет — const TSharedRef<SOperatorStackEditorWidget> Widget = Subsystem->GenerateWidget();
242 Записывает в WidgetIdentifier значение Widget->GetPanelId()
244 Объявляет — constexpr bool bForce = false;
245 Вызывает OnSelectionSetChanged(LevelEditor->GetElementSelectionSet(), bForce)
247 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float) { const UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get(); const TSharedPtr<SOperatorStackEditorWidget> Widget = GetOperatorStackEditorWidget(); if (Subsystem && Widget) { Subsystem->OnOperatorStackSpawnedDelegate.Broadcast(Widget.ToSharedRef()); } return false; }), 0)
260 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Content() [ Widget ]
```

<a id="sym-888775"></a>

## FOperatorStackEditorTabInstance::OnSpawnTab::__anon44758a240102

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 248 · function

```
FOperatorStackEditorTabInstance::OnSpawnTab::__anon44758a240102(float)
```

Лямбда AST · строки 248–258

```
247 Захват лямбды — [this]
249 Объявляет — const UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get();
250 Объявляет — const TSharedPtr<SOperatorStackEditorWidget> Widget = GetOperatorStackEditorWidget();
252 Если (Subsystem && Widget)
254   Вызывает Subsystem->OnOperatorStackSpawnedDelegate.Broadcast(Widget.ToSharedRef())
257 Возвращает false
```

<a id="sym-888776"></a>

## FOperatorStackEditorTabInstance::OnSelectionSetChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 268 · function

```
void FOperatorStackEditorTabInstance::OnSelectionSetChanged(const UTypedElementSelectionSet * InSelection,bool bInForce)
```

AST · строки 268–285

```
270 Если (!InSelection || !LevelEditorWeak.IsValid())
272   Завершает вызов без значения
276 Если (SelectionDelegateHandle.IsValid())
278   Вызывает FTSTicker::RemoveTicker(SelectionDelegateHandle)
279   Вызывает SelectionDelegateHandle.Reset()
283 Объявляет — TWeakObjectPtr<const UTypedElementSelectionSet> SelectionWeak(InSelection);
284 Записывает в SelectionDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FOperatorStackEditorTabInstance::CheckActiveSelection, SelectionWeak, bInForce))
```

<a id="sym-888777"></a>

## FOperatorStackEditorTabInstance::OnSelectionChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 287 · function

```
void FOperatorStackEditorTabInstance::OnSelectionChanged(UObject * InSelectionObject)
```

AST · строки 287–294

```
289 Если (const USelection* Selection = Cast<USelection>(InSelectionObject))
291   Объявляет — constexpr bool bForce = false;
292   Вызывает OnSelectionSetChanged(Selection->GetElementSelectionSet(), bForce)
```

<a id="sym-888778"></a>

## FOperatorStackEditorTabInstance::CheckActiveSelection

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 296 · function

```
bool FOperatorStackEditorTabInstance::CheckActiveSelection(float,TWeakObjectPtr<const UTypedElementSelectionSet> InSelectionWeak,bool bInForce)
```

AST с фрагментами · строки 296–392

```
298 Объявляет — const UTypedElementSelectionSet* Selection = InSelectionWeak.Get();
300 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
301 Если (!GEditor || !Selection || !LevelEditor.IsValid() || IsEngineExitRequested())
303   Возвращает false
306 Объявляет — TSet<UObject*> SelectedObjects(Selection->GetSelectedObjects());
308 Если (USelection* ActorSelection = GEditor->GetSelectedActors())
310   Объявляет — TArray<UObject*> Actors;
311   Вызывает ActorSelection->GetSelectedObjects(Actors)
312   Вызывает SelectedObjects.Append(Actors)
315 Если (USelection* ComponentSelection = GEditor->GetSelectedComponents())
317   Объявляет — TArray<UObject*> Components;
318   Вызывает ComponentSelection->GetSelectedObjects(Components)
319   Вызывает SelectedObjects.Append(Components)
322 Если (USelection* ObjectSelection = GEditor->GetSelectedObjects())
324   Объявляет — TArray<UObject*> Objects;
325   Вызывает ObjectSelection->GetSelectedObjects(Objects)
326   Вызывает SelectedObjects.Append(Objects)
329 Объявляет — TSharedPtr<SOperatorStackEditorWidget> Widget = GetOperatorStackEditorWidget();
331 Объявляет — const UWorld* const LevelEditorWorld = LevelEditor->GetWorld();
332 Объявляет — TArray<FOperatorStackEditorItemPtr> SelectedItems;
333 Вызывает Algo::TransformIf( SelectedObjects, SelectedItems, [LevelEditorWorld](const UObject* InObject) { return InObject && InObject->GetWorld() == LevelEditorWorld; }, [](UObject* InObject) { return MakeShared<FOperatorStackEditorObjectItem>(InObject); })
345 Если (!Widget.IsValid() && SelectedItems.IsEmpty())
347   Возвращает false
350 Объявляет — const FOperatorStackEditorContext NewContext(SelectedItems);
352 Если (!bInForce && Widget.IsValid() && Widget->GetContext() && *Widget->GetContext().Get() == NewContext)
357   Возвращает false
360 Если (!Widget.IsValid())
363   Объявляет — const UOperatorStackEditorSubsystem* Subsystem = UOperatorStackEditorSubsystem::Get();
365   Вызывает check(!!Subsystem)
367   Объявляет — bool bInvokeTab = false;
368   Вызывает Subsystem->ForEachCustomization([this, &NewContext, &bInvokeTab](UOperatorStackEditorStackCustomization* InCustomization)->bool { if (InCustomization && InCustomization->ShouldFocusCustomization(NewContext)) { bInvokeTab = true; return false; } return true; })
379   Если (bInvokeTab)
381     Вызывает InvokeTab()
382     Записывает в Widget значение GetOperatorStackEditorWidget()
386 Если (Widget.IsValid())
388   Вызывает Widget->SetContext(NewContext)
391 Возвращает false
```

<a id="sym-888779"></a>

## FOperatorStackEditorTabInstance::CheckActiveSelection::__anon44758a240202

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 337 · function

```
FOperatorStackEditorTabInstance::CheckActiveSelection::__anon44758a240202(const UObject* InObject)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [LevelEditorWorld]
338 Возвращает InObject && InObject->GetWorld() == LevelEditorWorld
```

<a id="sym-888780"></a>

## FOperatorStackEditorTabInstance::CheckActiveSelection::__anon44758a240302

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 341 · function

```
FOperatorStackEditorTabInstance::CheckActiveSelection::__anon44758a240302(UObject* InObject)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — []
342 Возвращает MakeShared<FOperatorStackEditorObjectItem>(InObject)
```

<a id="sym-888781"></a>

## FOperatorStackEditorTabInstance::CheckActiveSelection::__anon44758a240402

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 369 · function

```
bool FOperatorStackEditorTabInstance::CheckActiveSelection::__anon44758a240402(UOperatorStackEditorStackCustomization* InCustomization)
```

Лямбда AST · строки 369–377

```
368 Захват лямбды — [this, &NewContext, &bInvokeTab]
370 Если (InCustomization && InCustomization->ShouldFocusCustomization(NewContext))
372   Записывает в bInvokeTab значение true
373   Возвращает false
376 Возвращает true
```

<a id="sym-888782"></a>

## FOperatorStackEditorTabInstance::UnregisterTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 394 · function

```
bool FOperatorStackEditorTabInstance::UnregisterTab()
```

AST · строки 394–411

```
396 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
398 Если (!LevelEditor.IsValid())
400   Возвращает false
403 Объявляет — const TSharedPtr<FTabManager> TabManager = LevelEditor->GetTabManager();
405 Если (!TabManager.IsValid())
407   Возвращает false
410 Возвращает TabManager->UnregisterTabSpawner(UOperatorStackEditorSubsystem::TabId)
```

<a id="sym-888783"></a>

## FOperatorStackEditorTabInstance::BindDelegates

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 413 · function

```
void FOperatorStackEditorTabInstance::BindDelegates()
```

AST · строки 413–425

```
415 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
417 Если (!LevelEditor.IsValid())
419   Завершает вызов без значения
422 Объявляет — constexpr bool bForce = false;
423 Вызывает LevelEditor->GetMutableElementSelectionSet()->OnChanged().AddSP(this, &FOperatorStackEditorTabInstance::OnSelectionSetChanged, bForce)
424 Вызывает USelection::SelectionChangedEvent.AddSP(this, &FOperatorStackEditorTabInstance::OnSelectionChanged)
```

<a id="sym-888784"></a>

## FOperatorStackEditorTabInstance::UnbindDelegates

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.cpp, строка 427 · function

```
void FOperatorStackEditorTabInstance::UnbindDelegates()
```

AST · строки 427–438

```
429 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorWeak.Pin();
431 Если (!LevelEditor.IsValid())
433   Завершает вызов без значения
436 Вызывает LevelEditor->GetMutableElementSelectionSet()->OnChanged().RemoveAll(this)
437 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
```

<a id="sym-888785"></a>

## FOperatorStackEditorTabInstance::FOperatorStackEditorTabInstance

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 18 · prototype

```
FOperatorStackEditorTabInstance::FOperatorStackEditorTabInstance(const TSharedRef<ILevelEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0889.md#sym-888766)

<a id="sym-888786"></a>

## FOperatorStackEditorTabInstance::~FOperatorStackEditorTabInstance

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 19 · prototype

```
FOperatorStackEditorTabInstance::~FOperatorStackEditorTabInstance()
```

[Разбор связанной реализации](symbols-0889.md#sym-888767)

<a id="sym-888787"></a>

## FOperatorStackEditorTabInstance::InvokeTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 21 · prototype

```
TSharedPtr<SDockTab> FOperatorStackEditorTabInstance::InvokeTab()
```

[Разбор связанной реализации](symbols-0889.md#sym-888768)

<a id="sym-888788"></a>

## FOperatorStackEditorTabInstance::CloseTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 22 · prototype

```
bool FOperatorStackEditorTabInstance::CloseTab()
```

[Разбор связанной реализации](symbols-0889.md#sym-888769)

<a id="sym-888789"></a>

## FOperatorStackEditorTabInstance::RefreshTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 23 · prototype

```
bool FOperatorStackEditorTabInstance::RefreshTab(UObject * InContext,bool bInForce)
```

[Разбор связанной реализации](symbols-0889.md#sym-888770)

<a id="sym-888790"></a>

## FOperatorStackEditorTabInstance::FocusTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 24 · prototype

```
bool FOperatorStackEditorTabInstance::FocusTab(const UObject * InContext,FName InIdentifier)
```

[Разбор связанной реализации](symbols-0889.md#sym-888771)

<a id="sym-888791"></a>

## FOperatorStackEditorTabInstance::GetOperatorStackEditorWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 26 · prototype

```
TSharedPtr<SOperatorStackEditorWidget> FOperatorStackEditorTabInstance::GetOperatorStackEditorWidget() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888772)

<a id="sym-888792"></a>

## FOperatorStackEditorTabInstance::RegisterTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 27 · prototype

```
bool FOperatorStackEditorTabInstance::RegisterTab()
```

[Разбор связанной реализации](symbols-0889.md#sym-888773)

<a id="sym-888793"></a>

## FOperatorStackEditorTabInstance::UnregisterTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 28 · prototype

```
bool FOperatorStackEditorTabInstance::UnregisterTab()
```

[Разбор связанной реализации](symbols-0889.md#sym-888782)

<a id="sym-888794"></a>

## FOperatorStackEditorTabInstance::GetLevelEditor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 30 · function

```
TSharedPtr<ILevelEditor> FOperatorStackEditorTabInstance::GetLevelEditor() const
```

Возвращает результат LevelEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LevelEditorWeak.Pin()
```

<a id="sym-888795"></a>

## FOperatorStackEditorTabInstance::BindDelegates

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 36 · prototype

```
void FOperatorStackEditorTabInstance::BindDelegates()
```

[Разбор связанной реализации](symbols-0889.md#sym-888783)

<a id="sym-888796"></a>

## FOperatorStackEditorTabInstance::UnbindDelegates

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 37 · prototype

```
void FOperatorStackEditorTabInstance::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0889.md#sym-888784)

<a id="sym-888797"></a>

## FOperatorStackEditorTabInstance::OnSpawnTab

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 39 · prototype

```
TSharedRef<SDockTab> FOperatorStackEditorTabInstance::OnSpawnTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0889.md#sym-888774)

<a id="sym-888798"></a>

## FOperatorStackEditorTabInstance::OnSelectionSetChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 40 · prototype

```
void FOperatorStackEditorTabInstance::OnSelectionSetChanged(const UTypedElementSelectionSet * InSelection,bool bInForce)
```

[Разбор связанной реализации](symbols-0889.md#sym-888776)

<a id="sym-888799"></a>

## FOperatorStackEditorTabInstance::OnSelectionChanged

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 41 · prototype

```
void FOperatorStackEditorTabInstance::OnSelectionChanged(UObject * InSelectionObject)
```

[Разбор связанной реализации](symbols-0889.md#sym-888777)

<a id="sym-888800"></a>

## FOperatorStackEditorTabInstance::CheckActiveSelection

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Private/Widgets/Tabs/OperatorStackEditorTabInstance.h, строка 43 · prototype

```
bool FOperatorStackEditorTabInstance::CheckActiveSelection(float,TWeakObjectPtr<const UTypedElementSelectionSet> InSelectionWeak,bool bInForce)
```

[Разбор связанной реализации](symbols-0889.md#sym-888778)

<a id="sym-888801"></a>

## FOperatorStackEditorBodyBuilder::SetCustomWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 16 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetCustomWidget(TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0889.md#sym-888553)

Комментарий исходника

```
Override the stack generated widget with a custom one
```

<a id="sym-888802"></a>

## FOperatorStackEditorBodyBuilder::SetShowDetailsView

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 19 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetShowDetailsView(bool bInShowDetailsView)
```

[Разбор связанной реализации](symbols-0889.md#sym-888554)

Комментарий исходника

```
Show a details view for the current item
```

<a id="sym-888803"></a>

## FOperatorStackEditorBodyBuilder::SetDetailsViewItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 22 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetDetailsViewItem(TSharedPtr<FOperatorStackEditorItem> InItem)
```

[Разбор связанной реализации](symbols-0889.md#sym-888555)

Комментарий исходника

```
Set the item that needs to be displayed by the details view overriding current item
```

<a id="sym-888804"></a>

## FOperatorStackEditorBodyBuilder::DisallowProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 25 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::DisallowProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0889.md#sym-888556)

Комментарий исходника

```
Disallow specific property in the details view
```

<a id="sym-888805"></a>

## FOperatorStackEditorBodyBuilder::DisallowCategory

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 28 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::DisallowCategory(const FName & InCategory)
```

[Разбор связанной реализации](symbols-0889.md#sym-888557)

Комментарий исходника

```
Disallow specific category in the details view
```

<a id="sym-888806"></a>

## FOperatorStackEditorBodyBuilder::AllowProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 31 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::AllowProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0889.md#sym-888558)

Комментарий исходника

```
Allow specific property in the details view
```

<a id="sym-888807"></a>

## FOperatorStackEditorBodyBuilder::AllowCategory

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 34 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::AllowCategory(const FName & InCategory)
```

[Разбор связанной реализации](symbols-0889.md#sym-888559)

Комментарий исходника

```
Allow specific category in the details view
```

<a id="sym-888808"></a>

## FOperatorStackEditorBodyBuilder::ExpandProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 37 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::ExpandProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0889.md#sym-888560)

Комментарий исходника

```
Expand property state in the details view
```

<a id="sym-888809"></a>

## FOperatorStackEditorBodyBuilder::CollapseProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 40 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::CollapseProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0889.md#sym-888561)

Комментарий исходника

```
Collapse property state in the details view
```

<a id="sym-888810"></a>

## FOperatorStackEditorBodyBuilder::SetEmptyBodyText

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 43 · prototype

```
FOperatorStackEditorBodyBuilder & FOperatorStackEditorBodyBuilder::SetEmptyBodyText(const FText & InText)
```

[Разбор связанной реализации](symbols-0889.md#sym-888562)

Комментарий исходника

```
Set a text that will be displayed when it is empty
```

<a id="sym-888811"></a>

## FOperatorStackEditorBodyBuilder::GetCustomWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 45 · function

```
TSharedPtr<SWidget> FOperatorStackEditorBodyBuilder::GetCustomWidget() const
```

AST · строки 45–48

```
47 Возвращает CustomWidget
```

<a id="sym-888812"></a>

## FOperatorStackEditorBodyBuilder::GetShowDetailsView

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 50 · function

```
bool FOperatorStackEditorBodyBuilder::GetShowDetailsView() const
```

AST · строки 50–53

```
52 Возвращает bShowDetailsView
```

<a id="sym-888813"></a>

## FOperatorStackEditorBodyBuilder::GetDetailsViewItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 55 · function

```
TSharedPtr<FOperatorStackEditorItem> FOperatorStackEditorBodyBuilder::GetDetailsViewItem() const
```

AST · строки 55–58

```
57 Возвращает DetailsViewItem
```

<a id="sym-888814"></a>

## FOperatorStackEditorBodyBuilder::GetDisallowedDetailsViewItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 60 · function

```
const TArray<TSharedRef<FCustomDetailsViewItemId>> & FOperatorStackEditorBodyBuilder::GetDisallowedDetailsViewItems() const
```

Границы Ctags · строки 60–63

```
62 Возвращает DisallowedDetailsViewItems
```

<a id="sym-888815"></a>

## FOperatorStackEditorBodyBuilder::GetAllowedDetailsViewItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 65 · function

```
const TArray<TSharedRef<FCustomDetailsViewItemId>> & FOperatorStackEditorBodyBuilder::GetAllowedDetailsViewItems() const
```

Границы Ctags · строки 65–68

```
67 Возвращает AllowedDetailsViewItems
```

<a id="sym-888816"></a>

## FOperatorStackEditorBodyBuilder::GetCollapsedDetailsViewItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 70 · function

```
const TArray<TSharedRef<FCustomDetailsViewItemId>> & FOperatorStackEditorBodyBuilder::GetCollapsedDetailsViewItems() const
```

Границы Ctags · строки 70–73

```
72 Возвращает CollapsedDetailsViewItems
```

<a id="sym-888817"></a>

## FOperatorStackEditorBodyBuilder::GetExpandedDetailsViewItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 75 · function

```
const TArray<TSharedRef<FCustomDetailsViewItemId>> & FOperatorStackEditorBodyBuilder::GetExpandedDetailsViewItems() const
```

Границы Ctags · строки 75–78

```
77 Возвращает ExpandedDetailsViewItems
```

<a id="sym-888818"></a>

## FOperatorStackEditorBodyBuilder::GetEmptyBodyText

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorBodyBuilder.h, строка 80 · function

```
const FText & FOperatorStackEditorBodyBuilder::GetEmptyBodyText() const
```

Границы Ctags · строки 80–83

```
82 Возвращает EmptyBodyText
```

<a id="sym-888819"></a>

## FOperatorStackEditorHeaderBuilder::SetIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 32 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetIcon(const FSlateBrush * InIcon)
```

[Разбор связанной реализации](symbols-0889.md#sym-888563)

Комментарий исходника

```
Set the icon to display for this item header
```

<a id="sym-888820"></a>

## FOperatorStackEditorHeaderBuilder::SetLabel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 35 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0889.md#sym-888564)

Комментарий исходника

```
Set the label to display for this item header
```

<a id="sym-888821"></a>

## FOperatorStackEditorHeaderBuilder::SetTooltip

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 38 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetTooltip(const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0889.md#sym-888565)

Комментарий исходника

```
Set the tooltip to display for this item header
```

<a id="sym-888822"></a>

## FOperatorStackEditorHeaderBuilder::SetBorderColor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 41 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetBorderColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0889.md#sym-888566)

Комментарий исходника

```
Sets the border color surrounding the item
```

<a id="sym-888823"></a>

## FOperatorStackEditorHeaderBuilder::SetProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 44 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0889.md#sym-888573)

Комментарий исходника

```
Set a single property to expose in the header, like a boolean
```

<a id="sym-888824"></a>

## FOperatorStackEditorHeaderBuilder::SetToolbarMenu

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 47 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetToolbarMenu(const FName & InActionMenuName)
```

[Разбор связанной реализации](symbols-0889.md#sym-888574)

Комментарий исходника

```
Set a small menu that contains icon entries on the right
```

<a id="sym-888825"></a>

## FOperatorStackEditorHeaderBuilder::SetToolMenu

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 50 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetToolMenu(const FName & InToolMenuName,const FText & InToolMenuLabel,const FSlateBrush * InToolMenuIcon)
```

[Разбор связанной реализации](symbols-0889.md#sym-888575)

Комментарий исходника

```
Set a menu that appears when we press a button with a label and icon in the header
```

<a id="sym-888826"></a>

## FOperatorStackEditorHeaderBuilder::SetSearchAllowed

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 53 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetSearchAllowed(bool bInSearchable)
```

[Разбор связанной реализации](symbols-0889.md#sym-888576)

Комментарий исходника

```
Allow search on this item, if the stack header is searchable a search box will appear
```

<a id="sym-888827"></a>

## FOperatorStackEditorHeaderBuilder::SetSearchKeywords

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 56 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetSearchKeywords(const TSet<FString> & InKeywords)
```

[Разбор связанной реализации](symbols-0889.md#sym-888577)

Комментарий исходника

```
Sets keywords for this item, if the keyword is contained inside this item will show
```

<a id="sym-888828"></a>

## FOperatorStackEditorHeaderBuilder::SetSearchPinnedKeywords

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 59 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetSearchPinnedKeywords(const TSet<FString> & InKeywords)
```

[Разбор связанной реализации](symbols-0889.md#sym-888578)

Комментарий исходника

```
Sets pinned keywords on root item, they will appear on top of the search bar
```

<a id="sym-888829"></a>

## FOperatorStackEditorHeaderBuilder::SetExpandable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 62 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetExpandable(bool bInExpandable)
```

[Разбор связанной реализации](symbols-0889.md#sym-888579)

Комментарий исходника

```
Whether the item is expandable
```

<a id="sym-888830"></a>

## FOperatorStackEditorHeaderBuilder::SetStartsExpanded

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 65 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetStartsExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0889.md#sym-888567)

Комментарий исходника

```
Whether the item starts expanded or collapsed
```

<a id="sym-888831"></a>

## FOperatorStackEditorHeaderBuilder::SetDraggable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 68 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetDraggable(bool bInDraggable)
```

[Разбор связанной реализации](symbols-0889.md#sym-888568)

Комментарий исходника

```
Whether the item is draggable
```

<a id="sym-888832"></a>

## FOperatorStackEditorHeaderBuilder::SetCommandList

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 71 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetCommandList(TSharedPtr<FUICommandList> InCommands)
```

[Разбор связанной реализации](symbols-0889.md#sym-888569)

Комментарий исходника

```
Sets available commands on this item
```

<a id="sym-888833"></a>

## FOperatorStackEditorHeaderBuilder::SetContextMenu

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 74 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetContextMenu(const FName & InToolMenuName)
```

[Разбор связанной реализации](symbols-0889.md#sym-888570)

Комментарий исходника

```
Sets context menu name on this item
```

<a id="sym-888834"></a>

## FOperatorStackEditorHeaderBuilder::SetCustomWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 77 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetCustomWidget(TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0889.md#sym-888571)

Комментарий исходника

```
Sets the custom widget replacing the stack generated widget
```

<a id="sym-888835"></a>

## FOperatorStackEditorHeaderBuilder::SetMessageBox

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 80 · prototype

```
FOperatorStackEditorHeaderBuilder & FOperatorStackEditorHeaderBuilder::SetMessageBox(const TAttribute<EOperatorStackEditorMessageType> & InType,const TAttribute<FText> & InText)
```

[Разбор связанной реализации](symbols-0889.md#sym-888572)

Комментарий исходника

```
Sets whether to show a message box in the header for warning, error, success operations
```

<a id="sym-888836"></a>

## FOperatorStackEditorHeaderBuilder::GetIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 82 · function

```
const FSlateBrush * FOperatorStackEditorHeaderBuilder::GetIcon() const
```

AST · строки 82–85

```
84 Возвращает Icon
```

<a id="sym-888837"></a>

## FOperatorStackEditorHeaderBuilder::GetLabel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 87 · function

```
const FText & FOperatorStackEditorHeaderBuilder::GetLabel() const
```

Границы Ctags · строки 87–90

```
89 Возвращает Label
```

<a id="sym-888838"></a>

## FOperatorStackEditorHeaderBuilder::GetTooltip

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 92 · function

```
const FText & FOperatorStackEditorHeaderBuilder::GetTooltip() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Tooltip
```

<a id="sym-888839"></a>

## FOperatorStackEditorHeaderBuilder::GetBorderColor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 97 · function

```
const FLinearColor & FOperatorStackEditorHeaderBuilder::GetBorderColor() const
```

Границы Ctags · строки 97–100

```
99 Возвращает BorderColor
```

<a id="sym-888840"></a>

## FOperatorStackEditorHeaderBuilder::GetToolbarMenuName

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 102 · function

```
const FName & FOperatorStackEditorHeaderBuilder::GetToolbarMenuName() const
```

Границы Ctags · строки 102–105

```
104 Возвращает ToolbarMenuName
```

<a id="sym-888841"></a>

## FOperatorStackEditorHeaderBuilder::GetProperty

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 107 · function

```
const TSharedPtr<FCustomDetailsViewItemId> & FOperatorStackEditorHeaderBuilder::GetProperty() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Property
```

<a id="sym-888842"></a>

## FOperatorStackEditorHeaderBuilder::GetToolMenuName

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 112 · function

```
const FName & FOperatorStackEditorHeaderBuilder::GetToolMenuName() const
```

Границы Ctags · строки 112–115

```
114 Возвращает ToolMenuName
```

<a id="sym-888843"></a>

## FOperatorStackEditorHeaderBuilder::GetToolMenuIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 117 · function

```
const FSlateBrush * FOperatorStackEditorHeaderBuilder::GetToolMenuIcon() const
```

AST · строки 117–120

```
119 Возвращает ToolMenuIcon
```

<a id="sym-888844"></a>

## FOperatorStackEditorHeaderBuilder::GetToolMenuLabel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 122 · function

```
const FText & FOperatorStackEditorHeaderBuilder::GetToolMenuLabel() const
```

Границы Ctags · строки 122–125

```
124 Возвращает ToolMenuLabel
```

<a id="sym-888845"></a>

## FOperatorStackEditorHeaderBuilder::GetSearchAllowed

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 127 · function

```
bool FOperatorStackEditorHeaderBuilder::GetSearchAllowed() const
```

AST · строки 127–130

```
129 Возвращает bSearchAllowed
```

<a id="sym-888846"></a>

## FOperatorStackEditorHeaderBuilder::GetSearchKeywords

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 132 · function

```
const TSet<FString> & FOperatorStackEditorHeaderBuilder::GetSearchKeywords() const
```

Границы Ctags · строки 132–135

```
134 Возвращает SearchKeywords
```

<a id="sym-888847"></a>

## FOperatorStackEditorHeaderBuilder::GetSearchPinnedKeywords

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 137 · function

```
const TSet<FString> & FOperatorStackEditorHeaderBuilder::GetSearchPinnedKeywords() const
```

Границы Ctags · строки 137–140

```
139 Возвращает SearchPinnedKeywords
```

<a id="sym-888848"></a>

## FOperatorStackEditorHeaderBuilder::GetExpandable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 142 · function

```
bool FOperatorStackEditorHeaderBuilder::GetExpandable() const
```

AST · строки 142–145

```
144 Возвращает bExpandable
```

<a id="sym-888849"></a>

## FOperatorStackEditorHeaderBuilder::GetStartsExpanded

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 147 · function

```
bool FOperatorStackEditorHeaderBuilder::GetStartsExpanded() const
```

AST · строки 147–150

```
149 Возвращает bStartsExpanded
```

<a id="sym-888850"></a>

## FOperatorStackEditorHeaderBuilder::GetDraggable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 152 · function

```
bool FOperatorStackEditorHeaderBuilder::GetDraggable() const
```

AST · строки 152–155

```
154 Возвращает bDraggable
```

<a id="sym-888851"></a>

## FOperatorStackEditorHeaderBuilder::GetCommandList

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 157 · function

```
const TSharedPtr<FUICommandList> & FOperatorStackEditorHeaderBuilder::GetCommandList() const
```

Границы Ctags · строки 157–160

```
159 Возвращает CommandList
```

<a id="sym-888852"></a>

## FOperatorStackEditorHeaderBuilder::GetContextMenuName

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 162 · function

```
const FName & FOperatorStackEditorHeaderBuilder::GetContextMenuName() const
```

Границы Ctags · строки 162–165

```
164 Возвращает ContextMenuName
```

<a id="sym-888853"></a>

## FOperatorStackEditorHeaderBuilder::GetCustomWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 167 · function

```
TSharedPtr<SWidget> FOperatorStackEditorHeaderBuilder::GetCustomWidget() const
```

AST · строки 167–170

```
169 Возвращает CustomWidget
```

<a id="sym-888854"></a>

## FOperatorStackEditorHeaderBuilder::GetMessageBoxType

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 172 · function

```
const TAttribute<EOperatorStackEditorMessageType> & FOperatorStackEditorHeaderBuilder::GetMessageBoxType() const
```

Границы Ctags · строки 172–175

```
174 Возвращает MessageBoxType
```

<a id="sym-888855"></a>

## FOperatorStackEditorHeaderBuilder::GetMessageBoxText

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Builders/OperatorStackEditorHeaderBuilder.h, строка 177 · function

```
const TAttribute<FText> & FOperatorStackEditorHeaderBuilder::GetMessageBoxText() const
```

Границы Ctags · строки 177–180

```
179 Возвращает MessageBoxText
```

<a id="sym-888856"></a>

## FOperatorStackEditorContext::FOperatorStackEditorContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorContext.h, строка 11 · prototype

```
FOperatorStackEditorContext::FOperatorStackEditorContext()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-888857"></a>

## FOperatorStackEditorContext::FOperatorStackEditorContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorContext.h, строка 12 · function

```
FOperatorStackEditorContext::FOperatorStackEditorContext(const TArray<TSharedPtr<FOperatorStackEditorItem>> & InItems)
```

AST · строки 12–33

```
13 Инициализирует — : Items(InItems)
15 Записывает в CachedHash значение 0
17 Объявляет — TSet<uint32> Hashes;
18 Вызывает Hashes.Reserve(InItems.Num())
19 Перебор — for (const TSharedPtr<FOperatorStackEditorItem>& Item : InItems)
21   Если (Item.IsValid())
23     Объявляет — const uint32 ItemHash = Item->GetHash();
24     Объявляет — bool bIsAlreadyInSet = false;
25     Вызывает Hashes.Add(ItemHash, &bIsAlreadyInSet)
27     Если (!bIsAlreadyInSet)
29       Обновляет CachedHash операцией += с ItemHash
```

<a id="sym-888858"></a>

## FOperatorStackEditorContext::GetItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorContext.h, строка 36 · function

```
TConstArrayView<TSharedPtr<FOperatorStackEditorItem>> FOperatorStackEditorContext::GetItems() const
```

AST · строки 36–39

```
38 Возвращает Items
```

<a id="sym-888859"></a>

## GetTypeHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorContext.h, строка 41 · function

```
uint32 GetTypeHash(const FOperatorStackEditorContext & InItem)
```

AST · строки 41–44

```
43 Возвращает InItem.CachedHash
```

<a id="sym-888860"></a>

## FOperatorStackEditorContext::operator ==

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorContext.h, строка 46 · function

```
bool FOperatorStackEditorContext::operator ==(const FOperatorStackEditorContext & InOther) const
```

Результат определяет оператор == для левого операнда CachedHash и правого операнда InOther.CachedHash.

AST · строки 46–49

```
48 Возвращает CachedHash == InOther.CachedHash
```

<a id="sym-888861"></a>

## UOperatorStackEditorMenuContext::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorMenuContext.h, строка 19 · function

```
TSharedPtr<FOperatorStackEditorContext> UOperatorStackEditorMenuContext::GetContext() const
```

Возвращает результат ContextWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ContextWeak.Pin()
```

<a id="sym-888862"></a>

## UOperatorStackEditorMenuContext::SetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorMenuContext.h, строка 24 · function

```
void UOperatorStackEditorMenuContext::SetContext(TSharedPtr<FOperatorStackEditorContext> InContext)
```

Выполняет присваивание ContextWeak из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в ContextWeak значение InContext
```

<a id="sym-888863"></a>

## UOperatorStackEditorMenuContext::GetItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorMenuContext.h, строка 29 · function

```
TSharedPtr<FOperatorStackEditorItem> UOperatorStackEditorMenuContext::GetItem() const
```

Возвращает результат ItemWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ItemWeak.Pin()
```

<a id="sym-888864"></a>

## UOperatorStackEditorMenuContext::SetItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Contexts/OperatorStackEditorMenuContext.h, строка 34 · function

```
void UOperatorStackEditorMenuContext::SetItem(TSharedPtr<FOperatorStackEditorItem> InItem)
```

Выполняет присваивание ItemWeak из InItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в ItemWeak значение InItem
```

<a id="sym-888865"></a>

## UOperatorStackEditorStackCustomization::UOperatorStackEditorStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 34 · function

```
UOperatorStackEditorStackCustomization::UOperatorStackEditorStackCustomization()
```

AST · строки 34–36

```
35 Инициализирует — : UOperatorStackEditorStackCustomization(NAME_None, FText::GetEmpty())
36 Пустое тело функции.
```

<a id="sym-888866"></a>

## UOperatorStackEditorStackCustomization::UOperatorStackEditorStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 38 · function

```
UOperatorStackEditorStackCustomization::UOperatorStackEditorStackCustomization(const FName & InIdentifier,const FText & InLabel,int32 InPriority=INDEX_NONE)
```

AST · строки 38–42

```
39 Инициализирует — : Identifier(InIdentifier) , Label(InLabel) , Priority(InPriority)
42 Пустое тело функции.
```

<a id="sym-888867"></a>

## UOperatorStackEditorStackCustomization::RegisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 45 · prototype

```
bool UOperatorStackEditorStackCustomization::RegisterCustomizationFor(const UStruct * InItemDefinition)
```

[Разбор связанной реализации](symbols-0889.md#sym-888580)

Комментарий исходника

```
Registers items with this definition that can use this customization
```

<a id="sym-888868"></a>

## UOperatorStackEditorStackCustomization::RegisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 46 · prototype

```
bool UOperatorStackEditorStackCustomization::RegisterCustomizationFor(const FFieldClass * InItemDefinition)
```

[Разбор связанной реализации](symbols-0889.md#sym-888581)

<a id="sym-888869"></a>

## UOperatorStackEditorStackCustomization::UnregisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 49 · prototype

```
bool UOperatorStackEditorStackCustomization::UnregisterCustomizationFor(const UStruct * InItemDefinition)
```

[Разбор связанной реализации](symbols-0889.md#sym-888582)

Комментарий исходника

```
Unregisters item definition for this customization
```

<a id="sym-888870"></a>

## UOperatorStackEditorStackCustomization::UnregisterCustomizationFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 50 · prototype

```
bool UOperatorStackEditorStackCustomization::UnregisterCustomizationFor(const FFieldClass * InItemDefinition)
```

[Разбор связанной реализации](symbols-0889.md#sym-888583)

<a id="sym-888871"></a>

## UOperatorStackEditorStackCustomization::IsCustomizationSupportedFor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 53 · prototype

```
bool UOperatorStackEditorStackCustomization::IsCustomizationSupportedFor(const FOperatorStackEditorItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888584)

Комментарий исходника

```
Checks if this customization is supported for this item
```

<a id="sym-888872"></a>

## UOperatorStackEditorStackCustomization::GetRootItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 56 · function

```
bool UOperatorStackEditorStackCustomization::GetRootItem(const FOperatorStackEditorContext & InContext,FOperatorStackEditorItemPtr & OutRootItem) const
```

AST · строки 56–59

```
58 Возвращает OutRootItem.IsValid() && OutRootItem->HasValue()
```

<a id="sym-888873"></a>

## UOperatorStackEditorStackCustomization::GetChildrenItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 62 · function

```
bool UOperatorStackEditorStackCustomization::GetChildrenItem(const FOperatorStackEditorItemPtr & InItem,TArray<FOperatorStackEditorItemPtr> & OutChildrenItems) const
```

AST · строки 62–65

```
64 Возвращает !OutChildrenItems.IsEmpty()
```

<a id="sym-888874"></a>

## UOperatorStackEditorStackCustomization::CustomizeStackHeader

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 68 · function

```
void UOperatorStackEditorStackCustomization::CustomizeStackHeader(const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InStackHeaderBuilder)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-888875"></a>

## UOperatorStackEditorStackCustomization::CustomizeStackBody

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 71 · function

```
void UOperatorStackEditorStackCustomization::CustomizeStackBody(const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorBodyBuilder & InStackBodyBuilder)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-888876"></a>

## UOperatorStackEditorStackCustomization::CustomizeItemHeader

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 74 · function

```
void UOperatorStackEditorStackCustomization::CustomizeItemHeader(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-888877"></a>

## UOperatorStackEditorStackCustomization::CustomizeItemBody

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 77 · function

```
void UOperatorStackEditorStackCustomization::CustomizeItemBody(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorBodyBuilder & InBodyBuilder)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-888878"></a>

## UOperatorStackEditorStackCustomization::CustomizeItemFooter

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 80 · function

```
void UOperatorStackEditorStackCustomization::CustomizeItemFooter(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorFooterBuilder & InFooterBuilder)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-888879"></a>

## UOperatorStackEditorStackCustomization::OnIsItemSelectable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 83 · function

```
bool UOperatorStackEditorStackCustomization::OnIsItemSelectable(const FOperatorStackEditorItemPtr & InItem)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-888880"></a>

## UOperatorStackEditorStackCustomization::OnIsItemDraggable

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 89 · function

```
bool UOperatorStackEditorStackCustomization::OnIsItemDraggable(const FOperatorStackEditorItemPtr & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-888881"></a>

## UOperatorStackEditorStackCustomization::OnItemCanAcceptDrop

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 95 · function

```
TOptional<EItemDropZone> UOperatorStackEditorStackCustomization::OnItemCanAcceptDrop(const TArray<FOperatorStackEditorItemPtr> & InDraggedItems,const FOperatorStackEditorItemPtr & InTargetItem,EItemDropZone InTargetZone)
```

AST · строки 95–98

```
97 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-888882"></a>

## UOperatorStackEditorStackCustomization::OnDropItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 101 · function

```
void UOperatorStackEditorStackCustomization::OnDropItem(const TArray<FOperatorStackEditorItemPtr> & InDraggedItems,const FOperatorStackEditorItemPtr & InTargetItem,EItemDropZone InTargetZone)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-888883"></a>

## UOperatorStackEditorStackCustomization::GetIdentifier

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 104 · function

```
const FName & UOperatorStackEditorStackCustomization::GetIdentifier() const
```

Границы Ctags · строки 104–107

```
106 Возвращает Identifier
```

<a id="sym-888884"></a>

## UOperatorStackEditorStackCustomization::GetLabel

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 110 · function

```
const FText & UOperatorStackEditorStackCustomization::GetLabel() const
```

Границы Ctags · строки 110–113

```
112 Возвращает Label
```

<a id="sym-888885"></a>

## UOperatorStackEditorStackCustomization::GetPriority

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 116 · function

```
int32 UOperatorStackEditorStackCustomization::GetPriority() const
```

AST · строки 116–119

```
118 Возвращает Priority
```

<a id="sym-888886"></a>

## UOperatorStackEditorStackCustomization::GetIcon

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 122 · prototype

```
const FSlateBrush * UOperatorStackEditorStackCustomization::GetIcon() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888585)

Комментарий исходника

```
Get the displayed icon of this customization
```

<a id="sym-888887"></a>

## UOperatorStackEditorStackCustomization::RefreshActiveSelection

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 125 · prototype

```
void UOperatorStackEditorStackCustomization::RefreshActiveSelection(UObject * InContext,bool bInForce) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888586)

Комментарий исходника

```
Refresh the selection linked to this context
```

<a id="sym-888888"></a>

## UOperatorStackEditorStackCustomization::FocusCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 128 · prototype

```
void UOperatorStackEditorStackCustomization::FocusCustomization(const UObject * InContext) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888587)

Комментарий исходника

```
Switches section of operator stack and select this customization for this context
```

<a id="sym-888889"></a>

## UOperatorStackEditorStackCustomization::ShouldFocusCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Customizations/OperatorStackEditorStackCustomization.h, строка 131 · function

```
bool UOperatorStackEditorStackCustomization::ShouldFocusCustomization(const FOperatorStackEditorContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-888890"></a>

## FOperatorStackEditorGroupItem::FOperatorStackEditorGroupItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorGroupItem.h, строка 10 · function

```
FOperatorStackEditorGroupItem::FOperatorStackEditorGroupItem(const TArray<FOperatorStackEditorItemPtr> & InItems,const FOperatorStackEditorItemType & InType)
```

AST с фрагментами · строки 10–38

```
11 Инициализирует — : FOperatorStackEditorItem( InType )
15 Записывает в CachedHash значение 0
17 Объявляет — TSet<uint32> Hashes;
18 Вызывает Hashes.Reserve(InItems.Num())
19 Перебор — for (const FOperatorStackEditorItemPtr& Item : InItems)
21   Если (Item.IsValid())
24     Вызывает check(Item->GetValueCount() == 1)
27     Вызывает check(GetValueType() == Item->GetValueType())
29     Объявляет — const uint32 ItemHash = Item->GetHash();
30     Если (!Hashes.Contains(ItemHash))
32       Обновляет CachedHash операцией += с ItemHash
33       Вызывает Items.Add(Item)
34       Вызывает Hashes.Add(ItemHash)
```

<a id="sym-888891"></a>

## FOperatorStackEditorGroupItem::GetValueCount

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorGroupItem.h, строка 40 · function

```
uint32 FOperatorStackEditorGroupItem::GetValueCount() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Items.Num()
```

<a id="sym-888892"></a>

## FOperatorStackEditorGroupItem::HasValue

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorGroupItem.h, строка 45 · function

```
bool FOperatorStackEditorGroupItem::HasValue(uint32 InIndex) const
```

AST · строки 45–54

```
47 Если (Items.IsValidIndex(InIndex) && Items[InIndex].IsValid())
50   Возвращает Items[InIndex]->HasValue(0)
53 Возвращает FOperatorStackEditorItem::HasValue(InIndex)
```

<a id="sym-888893"></a>

## FOperatorStackEditorGroupItem::GetHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorGroupItem.h, строка 56 · function

```
uint32 FOperatorStackEditorGroupItem::GetHash() const
```

AST · строки 56–59

```
58 Возвращает CachedHash
```

<a id="sym-888894"></a>

## FOperatorStackEditorGroupItem::GetValuePtr

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorGroupItem.h, строка 61 · function

```
void * FOperatorStackEditorGroupItem::GetValuePtr(uint32 InIndex) const
```

AST · строки 61–70

```
63 Если (Items.IsValidIndex(InIndex) && Items[InIndex].IsValid())
66   Возвращает Items[InIndex]->GetValuePtr(0)
69 Возвращает FOperatorStackEditorItem::GetValuePtr(InIndex)
```

<a id="sym-888895"></a>

## FOperatorStackEditorItem::FOperatorStackEditorItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 18 · function

```
FOperatorStackEditorItem::FOperatorStackEditorItem(const FOperatorStackEditorItemType & InType)
```

AST · строки 18–20

```
19 Инициализирует — : ItemType(InType)
20 Пустое тело функции.
```

<a id="sym-888896"></a>

## FOperatorStackEditorItem::~FOperatorStackEditorItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 22 · prototype

```
FOperatorStackEditorItem::~FOperatorStackEditorItem()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-888897"></a>

## FOperatorStackEditorItem::IsA

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 28 · function

```
bool FOperatorStackEditorItem::IsA() const
```

AST · строки 28–68

```
31 Если (TIsDerivedFrom<InValueType, UStruct>::Value)
33   Если (const UStruct* ValueStruct = ItemType.Get<UStruct>())
35     Возвращает ValueStruct->IsA<InValueType>()
40 Если (TIsDerivedFrom<InValueType, UObject>::Value)
42   Объявляет — const UStruct* ValueStruct = InValueType::StaticClass();
43   Возвращает ItemType.IsChildOf<UStruct>(ValueStruct)
46 Иначе
46   Если (TModels<CStaticStructProvider, InValueType>::Value)
48     Объявляет — const UStruct* ValueStruct = InValueType::StaticStruct();
49     Возвращает ItemType.IsChildOf<UStruct>(ValueStruct)
52   Иначе
52     Если (TModels<CBaseStructureProvider, InValueType>::Value)
54       Объявляет — const UStruct* ValueStruct = TBaseStructure<InValueType>::Get();
55       Возвращает ItemType.IsChildOf<UStruct>(ValueStruct)
58     Иначе
58       Если (TIsDerivedFrom<InValueType, FProperty>::Value)
60         Объявляет — const FFieldClass* ValueClass = InValueType::StaticClass();
61         Возвращает ItemType.IsChildOf<FFieldClass>(ValueClass)
64       Иначе
66         Возвращает false
```

<a id="sym-888898"></a>

## FOperatorStackEditorItem::Get

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 74 · function

```
InValueType * FOperatorStackEditorItem::Get(uint32 InIndex) const
```

AST с фрагментами · строки 74–106

```
76 Вызывает check(InIndex < GetValueCount())
78 Если (!HasValue(InIndex))
80   Возвращает nullptr
83 Если (TIsDerivedFrom<InValueType, UObject>::Value)
85   Если (ItemType.GetTypeEnum() == EOperatorStackEditorItemType::Object)
87     Возвращает Cast<InValueType>(static_cast<UObject*>(GetValuePtr(InIndex)))
90 Иначе
90   Если (TModels_V<CStaticStructProvider, InValueType> || TModels_V<CBaseStructureProvider, InValueType>)
92     Если (ItemType.GetTypeEnum() == EOperatorStackEditorItemType::Struct)
94       Возвращает static_cast<InValueType*>(GetValuePtr(InIndex))
97   Иначе
97     Если (TIsPODType<InValueType>::Value)
99       Если (ItemType.GetTypeEnum() == EOperatorStackEditorItemType::Primitive)
101         Возвращает static_cast<InValueType*>(GetValuePtr(InIndex))
105 Возвращает nullptr
```

<a id="sym-888899"></a>

## FOperatorStackEditorItem::GetAsArray

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 112 · function

```
TArray<InValueType * > FOperatorStackEditorItem::GetAsArray() const
```

AST · строки 112–128

```
114 Объявляет — uint32 ValueCount = GetValueCount();
116 Объявляет — TArray<InValueType*> Values;
117 Вызывает Values.Reserve(ValueCount)
119 Цикл — for (uint32 Index = 0; Index < ValueCount; Index++)
121   Если (InValueType* Value = Get<InValueType>(Index))
123     Вызывает Values.Add(Value)
127 Возвращает Values
```

<a id="sym-888900"></a>

## FOperatorStackEditorItem::GetValueType

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 131 · function

```
const FOperatorStackEditorItemType & FOperatorStackEditorItem::GetValueType() const
```

Границы Ctags · строки 131–134

```
133 Возвращает ItemType
```

<a id="sym-888901"></a>

## FOperatorStackEditorItem::GetValueCount

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 137 · function

```
uint32 FOperatorStackEditorItem::GetValueCount() const
```

AST · строки 137–140

```
139 Возвращает 0
```

<a id="sym-888902"></a>

## FOperatorStackEditorItem::HasValue

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 143 · function

```
bool FOperatorStackEditorItem::HasValue() const
```

AST · строки 143–153

```
145 Объявляет — bool bHasValue = false;
147 Цикл — for (uint32 Index = 0; Index < GetValueCount(); Index++)
149   Обновляет bHasValue операцией |= с HasValue(Index)
152 Возвращает bHasValue
```

<a id="sym-888903"></a>

## FOperatorStackEditorItem::HasValue

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 156 · function

```
bool FOperatorStackEditorItem::HasValue(uint32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–159

```
158 Возвращает false
```

<a id="sym-888904"></a>

## FOperatorStackEditorItem::GetValuePtr

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 162 · function

```
void * FOperatorStackEditorItem::GetValuePtr(uint32 InIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 162–165

```
164 Возвращает nullptr
```

<a id="sym-888905"></a>

## FOperatorStackEditorItem::GetHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 168 · function

```
uint32 FOperatorStackEditorItem::GetHash() const
```

AST · строки 168–171

```
170 Возвращает CachedHash
```

<a id="sym-888906"></a>

## GetTypeHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 173 · function

```
uint32 GetTypeHash(const FOperatorStackEditorItem & InItem)
```

Возвращает результат InItem.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает InItem.GetHash()
```

<a id="sym-888907"></a>

## FOperatorStackEditorItem::operator ==

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItem.h, строка 178 · function

```
bool FOperatorStackEditorItem::operator ==(const FOperatorStackEditorItem & InOtherItem) const
```

AST · строки 178–186

```
180 Объявляет — const uint32 ThisHash = GetHash();
181 Объявляет — const uint32 OtherHash = InOtherItem.GetHash();
183 Возвращает ThisHash != 0 && OtherHash != 0 && ThisHash == OtherHash
```

<a id="sym-888908"></a>

## FOperatorStackEditorItemType::FOperatorStackEditorItemType

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 28 · function

```
FOperatorStackEditorItemType::FOperatorStackEditorItemType(const InTypeClass * InType,EOperatorStackEditorItemType InTypeEnum)
```

AST · строки 28–32

```
29 Инициализирует — : TypeClass(InType) , TypeEnum(InTypeEnum)
31 Пустое тело функции.
```

<a id="sym-888909"></a>

## FOperatorStackEditorItemType::IsChildOf

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 36 · function

```
bool FOperatorStackEditorItemType::IsChildOf(const InTypeClass * InOtherType) const
```

AST · строки 36–44

```
38 Если (TypeClass.HasSubtype<const InTypeClass*>())
40   Возвращает TypeClass.GetSubtype<const InTypeClass*>()->IsChildOf(InOtherType)
43 Возвращает false
```

<a id="sym-888910"></a>

## FOperatorStackEditorItemType::IsChildOf

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 46 · function

```
bool FOperatorStackEditorItemType::IsChildOf(const FOperatorStackEditorItemType * InOtherType) const
```

AST · строки 46–69

```
48 Если (!InOtherType)
50   Возвращает false
53 Если (TypeClass.GetCurrentSubtypeIndex() != InOtherType->TypeClass.GetCurrentSubtypeIndex())
55   Возвращает false
58 Если (TypeClass.GetCurrentSubtypeIndex() == 0)
60   Возвращает TypeClass.GetSubtype<const UStruct*>()->IsChildOf(InOtherType->TypeClass.GetSubtype<const UStruct*>())
63 Если (TypeClass.GetCurrentSubtypeIndex() == 1)
65   Возвращает TypeClass.GetSubtype<const FFieldClass*>()->IsChildOf(InOtherType->TypeClass.GetSubtype<const FFieldClass*>())
68 Возвращает false
```

<a id="sym-888911"></a>

## FOperatorStackEditorItemType::Get

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 73 · function

```
const InTypeClass * FOperatorStackEditorItemType::Get() const
```

AST · строки 73–76

```
75 Возвращает TypeClass.HasSubtype<const InTypeClass*>() ? TypeClass.GetSubtype<const InTypeClass*>() : nullptr
```

<a id="sym-888912"></a>

## FOperatorStackEditorItemType::GetTypeEnum

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 78 · function

```
EOperatorStackEditorItemType FOperatorStackEditorItemType::GetTypeEnum() const
```

AST · строки 78–81

```
80 Возвращает TypeEnum
```

<a id="sym-888913"></a>

## GetTypeHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 83 · function

```
uint32 GetTypeHash(const FOperatorStackEditorItemType & InItem)
```

AST · строки 83–98

```
85 Объявляет — uint32 TypeClassHash = 0;
87 Если (InItem.TypeClass.GetCurrentSubtypeIndex() == 0)
89   Записывает в TypeClassHash значение GetTypeHash(InItem.TypeClass.GetSubtype<const UStruct*>())
92 Если (InItem.TypeClass.GetCurrentSubtypeIndex() == 1)
94   Записывает в TypeClassHash значение GetTypeHash(InItem.TypeClass.GetSubtype<const FFieldClass*>())
97 Возвращает HashCombine(TypeClassHash, static_cast<uint32>(InItem.TypeEnum))
```

<a id="sym-888914"></a>

## FOperatorStackEditorItemType::operator ==

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorItemType.h, строка 100 · function

```
bool FOperatorStackEditorItemType::operator ==(const FOperatorStackEditorItemType & InOtherItem) const
```

AST · строки 100–106

```
102 Возвращает TypeEnum == InOtherItem.TypeEnum && TypeClass.GetCurrentSubtypeIndex() == InOtherItem.TypeClass.GetCurrentSubtypeIndex() && ((TypeClass.GetCurrentSubtypeIndex() == 0 && TypeClass.GetSubtype<const UStruct*>() == InOtherItem.TypeClass.GetSubtype<const UStruct*>()) || (TypeClass.GetCurrentSubtypeIndex() == 1 && TypeClass.GetSubtype<const FFieldClass*>() == InOtherItem.TypeClass.GetSubtype<const FFieldClass*>()))
```

<a id="sym-888915"></a>

## FOperatorStackEditorObjectItem::FOperatorStackEditorObjectItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorObjectItem.h, строка 19 · function

```
FOperatorStackEditorObjectItem::FOperatorStackEditorObjectItem(InValueType * InItem)
```

AST · строки 19–26

```
20 Инициализирует — : FOperatorStackEditorItem( FOperatorStackEditorItemType(InItem ? InItem->GetClass() : nullptr, EOperatorStackEditorItemType::Object) )
24 Записывает в ObjectWeak значение InItem
25 Записывает в CachedHash значение GetTypeHash(InItem)
```

<a id="sym-888916"></a>

## FOperatorStackEditorObjectItem::GetValueCount

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorObjectItem.h, строка 28 · function

```
uint32 FOperatorStackEditorObjectItem::GetValueCount() const
```

AST · строки 28–31

```
30 Возвращает 1
```

<a id="sym-888917"></a>

## FOperatorStackEditorObjectItem::HasValue

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorObjectItem.h, строка 33 · function

```
bool FOperatorStackEditorObjectItem::HasValue(uint32 InIndex) const
```

Возвращает результат ObjectWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ObjectWeak.IsValid()
```

<a id="sym-888918"></a>

## FOperatorStackEditorObjectItem::GetHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorObjectItem.h, строка 38 · function

```
uint32 FOperatorStackEditorObjectItem::GetHash() const
```

AST · строки 38–41

```
40 Возвращает CachedHash
```

<a id="sym-888919"></a>

## FOperatorStackEditorObjectItem::GetValuePtr

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorObjectItem.h, строка 43 · function

```
void * FOperatorStackEditorObjectItem::GetValuePtr(uint32 InIndex) const
```

Возвращает результат ObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ObjectWeak.Get()
```

<a id="sym-888920"></a>

## FOperatorStackEditorPrimitiveItem::FOperatorStackEditorPrimitiveItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorPrimitiveItem.h, строка 19 · function

```
FOperatorStackEditorPrimitiveItem::FOperatorStackEditorPrimitiveItem(FFieldClass * InFieldClass,InItemDefinition & InValue)
```

AST · строки 19–26

```
20 Инициализирует — : FOperatorStackEditorItem( FOperatorStackEditorItemType(InFieldClass, EOperatorStackEditorItemType::Primitive) )
24 Записывает в MemoryPtr значение reinterpret_cast<uint8*>(&InValue)
25 Записывает в CachedHash значение GetTypeHash(InValue)
```

<a id="sym-888921"></a>

## FOperatorStackEditorPrimitiveItem::GetValueCount

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorPrimitiveItem.h, строка 28 · function

```
uint32 FOperatorStackEditorPrimitiveItem::GetValueCount() const
```

AST · строки 28–31

```
30 Возвращает 1
```

<a id="sym-888922"></a>

## FOperatorStackEditorPrimitiveItem::HasValue

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorPrimitiveItem.h, строка 33 · function

```
bool FOperatorStackEditorPrimitiveItem::HasValue(uint32 InIndex) const
```

Результат определяет оператор != для левого операнда MemoryPtr и правого операнда nullptr.

AST · строки 33–36

```
35 Возвращает MemoryPtr != nullptr
```

<a id="sym-888923"></a>

## FOperatorStackEditorPrimitiveItem::GetHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorPrimitiveItem.h, строка 38 · function

```
uint32 FOperatorStackEditorPrimitiveItem::GetHash() const
```

AST · строки 38–41

```
40 Возвращает CachedHash
```

<a id="sym-888924"></a>

## FOperatorStackEditorPrimitiveItem::GetValuePtr

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorPrimitiveItem.h, строка 43 · function

```
void * FOperatorStackEditorPrimitiveItem::GetValuePtr(uint32 InIndex) const
```

AST · строки 43–46

```
45 Возвращает MemoryPtr
```

<a id="sym-888925"></a>

## FOperatorStackEditorStructItem::FOperatorStackEditorStructItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 20 · function

```
FOperatorStackEditorStructItem::FOperatorStackEditorStructItem(InValueType & InStruct)
```

AST · строки 20–31

```
21 Инициализирует — : FOperatorStackEditorItem( FOperatorStackEditorItemType(InValueType::StaticStruct(), EOperatorStackEditorItemType::Struct) )
25 Записывает в StructWeak значение MakeShared<FStructOnScope>(InValueType::StaticStruct(), reinterpret_cast<uint8*>(&InStruct))
27 Если (TModels<CGetTypeHashable, InValueType>::Value)
29   Записывает в CachedHash значение GetTypeHash(InStruct)
```

<a id="sym-888926"></a>

## FOperatorStackEditorStructItem::FOperatorStackEditorStructItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 36 · function

```
FOperatorStackEditorStructItem::FOperatorStackEditorStructItem(InValueType & InStruct)
```

AST · строки 36–47

```
37 Инициализирует — : FOperatorStackEditorItem( FOperatorStackEditorItemType(TBaseStructure<InValueType>::Get(), EOperatorStackEditorItemType::Struct) )
41 Записывает в StructWeak значение MakeShared<FStructOnScope>(TBaseStructure<InValueType>::Get(), reinterpret_cast<uint8*>(&InStruct))
43 Если (TModels<CGetTypeHashable, InValueType>::Value)
45   Записывает в CachedHash значение GetTypeHash(InStruct)
```

<a id="sym-888927"></a>

## FOperatorStackEditorStructItem::FOperatorStackEditorStructItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 50 · function

```
FOperatorStackEditorStructItem::FOperatorStackEditorStructItem(const TSharedPtr<FStructOnScope> & InStruct)
```

AST · строки 50–61

```
51 Инициализирует — : FOperatorStackEditorItem( FOperatorStackEditorItemType(InStruct.IsValid() ? InStruct->GetStruct() : nullptr, EOperatorStackEditorItemType::Struct) )
55 Записывает в StructWeak значение InStruct
57 Если (InStruct.IsValid())
59   Записывает в CachedHash значение HashCombine(GetTypeHash(ItemType), GetTypeHash(*InStruct->GetStructMemory()))
```

<a id="sym-888928"></a>

## FOperatorStackEditorStructItem::GetStructOnScope

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 63 · function

```
TSharedPtr<FStructOnScope> FOperatorStackEditorStructItem::GetStructOnScope() const
```

Возвращает результат StructWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает StructWeak.Pin()
```

<a id="sym-888929"></a>

## FOperatorStackEditorStructItem::GetValueCount

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 68 · function

```
uint32 FOperatorStackEditorStructItem::GetValueCount() const
```

AST · строки 68–71

```
70 Возвращает 1
```

<a id="sym-888930"></a>

## FOperatorStackEditorStructItem::HasValue

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 73 · function

```
bool FOperatorStackEditorStructItem::HasValue(uint32 InIndex) const
```

AST · строки 73–81

```
75 Если (const TSharedPtr<FStructOnScope> Struct = StructWeak.Pin())
77   Возвращает Struct->IsValid()
80 Возвращает false
```

<a id="sym-888931"></a>

## FOperatorStackEditorStructItem::GetHash

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 83 · function

```
uint32 FOperatorStackEditorStructItem::GetHash() const
```

AST · строки 83–86

```
85 Возвращает CachedHash
```

<a id="sym-888932"></a>

## FOperatorStackEditorStructItem::GetValuePtr

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorStructItem.h, строка 88 · function

```
void * FOperatorStackEditorStructItem::GetValuePtr(uint32 InIndex) const
```

AST · строки 88–96

```
90 Если (const TSharedPtr<FStructOnScope> Struct = StructWeak.Pin())
92   Возвращает Struct->GetStructMemory()
95 Возвращает nullptr
```

<a id="sym-888933"></a>

## FOperatorStackEditorTree::FOperatorStackEditorTree

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 13 · prototype

```
FOperatorStackEditorTree::FOperatorStackEditorTree(UOperatorStackEditorStackCustomization * InCustomization,FOperatorStackEditorContextPtr InContext)
```

[Разбор связанной реализации](symbols-0889.md#sym-888589)

<a id="sym-888934"></a>

## FOperatorStackEditorTree::GetRootItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 16 · prototype

```
FOperatorStackEditorItemPtr FOperatorStackEditorTree::GetRootItem() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888590)

Комментарий исходника

```
Get all top items supported by this customization
```

<a id="sym-888935"></a>

## FOperatorStackEditorTree::GetChildrenItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 19 · prototype

```
TArray<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetChildrenItems(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888591)

Комментарий исходника

```
Get supported children items from a supported item
```

<a id="sym-888936"></a>

## FOperatorStackEditorTree::GetParentItem

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 22 · prototype

```
FOperatorStackEditorItemPtr FOperatorStackEditorTree::GetParentItem(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888592)

Комментарий исходника

```
Get supported parent item from a supported child item
```

<a id="sym-888937"></a>

## FOperatorStackEditorTree::GetLeafItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 25 · prototype

```
TArray<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetLeafItems() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888593)

Комментарий исходника

```
Get all leaf supported item
```

<a id="sym-888938"></a>

## FOperatorStackEditorTree::GetAllItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 28 · prototype

```
TConstArrayView<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetAllItems() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888594)

Комментарий исходника

```
Get all supported items by this customization
```

<a id="sym-888939"></a>

## FOperatorStackEditorTree::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 31 · prototype

```
const FOperatorStackEditorContext & FOperatorStackEditorTree::GetContext() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888595)

Комментарий исходника

```
Get source context used to build this tree
```

<a id="sym-888940"></a>

## FOperatorStackEditorTree::GetCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 34 · prototype

```
UOperatorStackEditorStackCustomization * FOperatorStackEditorTree::GetCustomization() const
```

[Разбор связанной реализации](symbols-0889.md#sym-888596)

Комментарий исходника

```
Get the customization used to build this tree
```

<a id="sym-888941"></a>

## FOperatorStackEditorTree::Contains

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 37 · prototype

```
bool FOperatorStackEditorTree::Contains(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888597)

Комментарий исходника

```
Checks if an item is already contained in the tree
```

<a id="sym-888942"></a>

## FOperatorStackEditorTree::FOperatorStackEditorTreeNode::FOperatorStackEditorTreeNode

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 43 · prototype

```
FOperatorStackEditorTree::FOperatorStackEditorTreeNode::FOperatorStackEditorTreeNode(int32 InItemIndex,int32 InParentIndex)
```

[Разбор связанной реализации](symbols-0889.md#sym-888588)

<a id="sym-888943"></a>

## FOperatorStackEditorTree::GetSupportedChildrenItems

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 52 · prototype

```
TArray<FOperatorStackEditorItemPtr> FOperatorStackEditorTree::GetSupportedChildrenItems(const FOperatorStackEditorItemPtr & InParentItem) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888599)

<a id="sym-888944"></a>

## FOperatorStackEditorTree::BuildTreeInternal

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Items/OperatorStackEditorTree.h, строка 53 · prototype

```
void FOperatorStackEditorTree::BuildTreeInternal(const TArray<FOperatorStackEditorItemPtr> & InItems,int32 InParent)
```

[Разбор связанной реализации](symbols-0889.md#sym-888601)

<a id="sym-888945"></a>

## UOperatorStackEditorSubsystem::Get

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 27 · prototype

```
UOperatorStackEditorSubsystem * UOperatorStackEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0889.md#sym-888607)

<a id="sym-888946"></a>

## UOperatorStackEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 29 · function

```
UOperatorStackEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOperatorStackSpawned,TSharedRef<SOperatorStackEditorWidget>)
```

Границы Ctags · строки 29–34

```
33 Возвращает OnOperatorStackSpawnedDelegate
```

<a id="sym-888947"></a>

## UOperatorStackEditorSubsystem::Initialize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 37 · prototype

```
void UOperatorStackEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0889.md#sym-888608)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-888948"></a>

## UOperatorStackEditorSubsystem::Deinitialize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 38 · prototype

```
void UOperatorStackEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0889.md#sym-888609)

<a id="sym-888949"></a>

## UOperatorStackEditorSubsystem::RegisterStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 41 · prototype

```
bool UOperatorStackEditorSubsystem::RegisterStackCustomization(TSubclassOf<UOperatorStackEditorStackCustomization> InStackCustomizationClass)
```

[Разбор связанной реализации](symbols-0889.md#sym-888610)

<a id="sym-888950"></a>

## UOperatorStackEditorSubsystem::UnregisterStackCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 42 · prototype

```
bool UOperatorStackEditorSubsystem::UnregisterStackCustomization(TSubclassOf<UOperatorStackEditorStackCustomization> InStackCustomizationClass)
```

[Разбор связанной реализации](symbols-0889.md#sym-888611)

<a id="sym-888951"></a>

## UOperatorStackEditorSubsystem::ForEachCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 45 · prototype

```
bool UOperatorStackEditorSubsystem::ForEachCustomization(TFunctionRef<bool (UOperatorStackEditorStackCustomization *)> InFunction) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888615)

Комментарий исходника

```
Loops through each customization stack in priority order, stops if false returned within function
```

<a id="sym-888952"></a>

## UOperatorStackEditorSubsystem::GetCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 48 · prototype

```
UOperatorStackEditorStackCustomization * UOperatorStackEditorSubsystem::GetCustomization(const FName & InName) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888620)

Комментарий исходника

```
Get customization with identifier
```

<a id="sym-888953"></a>

## UOperatorStackEditorSubsystem::GenerateWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 51 · prototype

```
TSharedRef<SOperatorStackEditorWidget> UOperatorStackEditorSubsystem::GenerateWidget()
```

[Разбор связанной реализации](symbols-0889.md#sym-888612)

Комментарий исходника

```
Generate an operator stack widget
```

<a id="sym-888954"></a>

## UOperatorStackEditorSubsystem::FindWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 54 · prototype

```
TSharedPtr<SOperatorStackEditorWidget> UOperatorStackEditorSubsystem::FindWidget(int32 InId)
```

[Разбор связанной реализации](symbols-0889.md#sym-888613)

Комментарий исходника

```
Finds an existing operator stack widget
```

<a id="sym-888955"></a>

## UOperatorStackEditorSubsystem::FindWidgets

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 57 · prototype

```
TArray<TSharedPtr<SOperatorStackEditorWidget>> UOperatorStackEditorSubsystem::FindWidgets(const UWorld * InContext)
```

[Разбор связанной реализации](symbols-0889.md#sym-888614)

Комментарий исходника

```
Finds existing operator stack widgets within a provided context
```

<a id="sym-888956"></a>

## UOperatorStackEditorSubsystem::ForEachCustomizationWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 60 · prototype

```
bool UOperatorStackEditorSubsystem::ForEachCustomizationWidget(TFunctionRef<bool (TSharedRef<SOperatorStackEditorWidget>)> InFunction) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888617)

Комментарий исходника

```
Loops through each operator stack widgets available
```

<a id="sym-888957"></a>

## UOperatorStackEditorSubsystem::RefreshCustomizationWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 63 · prototype

```
void UOperatorStackEditorSubsystem::RefreshCustomizationWidget(UObject * InContext,bool bInForce)
```

[Разбор связанной реализации](symbols-0889.md#sym-888618)

Комментарий исходника

```
Refresh only selection of widget with specific context
```

<a id="sym-888958"></a>

## UOperatorStackEditorSubsystem::FocusCustomizationWidget

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 66 · prototype

```
void UOperatorStackEditorSubsystem::FocusCustomizationWidget(const UObject * InContext,FName InIdentifier)
```

[Разбор связанной реализации](symbols-0889.md#sym-888619)

Комментарий исходника

```
Focus customization widget with specific context
```

<a id="sym-888959"></a>

## UOperatorStackEditorSubsystem::ScanForStackCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 71 · prototype

```
void UOperatorStackEditorSubsystem::ScanForStackCustomizations()
```

[Разбор связанной реализации](symbols-0889.md#sym-888621)

<a id="sym-888960"></a>

## UOperatorStackEditorSubsystem::OnWidgetDestroyed

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 73 · prototype

```
void UOperatorStackEditorSubsystem::OnWidgetDestroyed(int32 InPanelId)
```

[Разбор связанной реализации](symbols-0889.md#sym-888622)

<a id="sym-888961"></a>

## UOperatorStackEditorSubsystem::OnLevelEditorCreated

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Subsystems/OperatorStackEditorSubsystem.h, строка 75 · prototype

```
void UOperatorStackEditorSubsystem::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0889.md#sym-888623)

<a id="sym-888962"></a>

## SOperatorStackEditorWidget::SetActiveCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 18 · function

```
void SOperatorStackEditorWidget::SetActiveCustomization(const FName & InCustomization)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-888963"></a>

## SOperatorStackEditorWidget::SetToolbarCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 21 · function

```
void SOperatorStackEditorWidget::SetToolbarCustomizations(const TArray<FName> & InCustomizations)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-888964"></a>

## SOperatorStackEditorWidget::GetToolbarCustomizations

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 24 · function

```
void SOperatorStackEditorWidget::GetToolbarCustomizations(TArray<UOperatorStackEditorStackCustomization * > & OutCustomizations)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-888965"></a>

## SOperatorStackEditorWidget::ShowToolbarCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 27 · function

```
void SOperatorStackEditorWidget::ShowToolbarCustomization(FName InCustomization)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-888966"></a>

## SOperatorStackEditorWidget::HideToolbarCustomization

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 30 · function

```
void SOperatorStackEditorWidget::HideToolbarCustomization(FName InCustomization)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-888967"></a>

## SOperatorStackEditorWidget::SetToolbarVisibility

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 33 · function

```
void SOperatorStackEditorWidget::SetToolbarVisibility(bool bInVisible)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-888968"></a>

## SOperatorStackEditorWidget::SetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 36 · function

```
void SOperatorStackEditorWidget::SetContext(const FOperatorStackEditorContext & InNewContext)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-888969"></a>

## SOperatorStackEditorWidget::SetKeyframeHandler

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 39 · function

```
void SOperatorStackEditorWidget::SetKeyframeHandler(TSharedPtr<IDetailKeyframeHandler> InKeyframeHandler)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-888970"></a>

## SOperatorStackEditorWidget::SetDetailColumnSize

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 42 · function

```
void SOperatorStackEditorWidget::SetDetailColumnSize(TSharedPtr<FDetailColumnSizeData> InDetailColumnSize)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-888971"></a>

## SOperatorStackEditorWidget::SetPanelTag

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 45 · function

```
void SOperatorStackEditorWidget::SetPanelTag(FName InTag)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-888972"></a>

## SOperatorStackEditorWidget::RefreshContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 48 · function

```
void SOperatorStackEditorWidget::RefreshContext()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-888973"></a>

## SOperatorStackEditorWidget::GetContext

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 51 · function

```
TSharedPtr<FOperatorStackEditorContext> SOperatorStackEditorWidget::GetContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–54

```
53 Возвращает nullptr
```

<a id="sym-888974"></a>

## SOperatorStackEditorWidget::GetPanelId

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 57 · function

```
int32 SOperatorStackEditorWidget::GetPanelId() const
```

AST · строки 57–60

```
59 Возвращает INDEX_NONE
```

<a id="sym-888975"></a>

## SOperatorStackEditorWidget::GetPanelTag

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/Public/Widgets/SOperatorStackEditorWidget.h, строка 63 · function

```
FName SOperatorStackEditorWidget::GetPanelTag() const
```

AST · строки 63–66

```
65 Возвращает NAME_None
```

<a id="sym-888976"></a>

## UE::PCapActorFactory::AddComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 28 · function

```
UActorComponent * UE::PCapActorFactory::AddComponent(TSubclassOf<UActorComponent> ComponentClass,AActor * OnActor,bool bLogMessageOnError=true)
```

AST · строки 28–68

```
30 Если (ComponentClass == nullptr)
32   Возвращает nullptr
35 Объявляет — USubobjectDataSubsystem* SubobjectSubsystem = GEngine->GetEngineSubsystem<USubobjectDataSubsystem>();
36 Объявляет — TArray<FSubobjectDataHandle> SubObjectHandles;
37 Вызывает SubobjectSubsystem->GatherSubobjectData(OnActor, SubObjectHandles)
38 Объявляет — FSubobjectDataHandle RootHandle = SubObjectHandles[0];
39 Объявляет — FAddNewSubobjectParams NewObjectParams;
40 Записывает в NewObjectParams.ParentHandle значение RootHandle
41 Записывает в NewObjectParams.NewClass значение ComponentClass
42 Записывает в NewObjectParams.bConformTransformToParent значение true
44 Объявляет — FText OutFailText;
45 Объявляет — FSubobjectDataHandle NewComponentHandle = SubobjectSubsystem->AddNewSubobject(NewObjectParams, OutFailText);
47 Объявляет — UActorComponent* Component = nullptr;
48 Если (NewComponentHandle.IsValid())
51   Записывает в Component значение const_cast<UActorComponent*>(NewComponentHandle.GetData()->GetObject<UActorComponent>())
53 Иначе
53   Если (bLogMessageOnError)
55     Объявляет — FFormatNamedArguments FormatArguments;
56     Вызывает FormatArguments.Add(TEXT("Actor"), FText::FromString(OnActor->GetName()))
57     Вызывает FormatArguments.Add(TEXT("ComponentType"), FText::FromString(ComponentClass->GetName()))
58     Вызывает FormatArguments.Add(TEXT("ErrorMessage"), OutFailText)
60     Объявляет — FText Message = FText::Format( LOCTEXT("PCapActorFactoryAddComponentFail", "Unable to add Component {ComponentType} to {Actor}, error: {ErrorMessage}"), FormatArguments);
64     Вызывает FMessageLog(FPerformanceCaptureModule::MessageLogName).Error(Message)
67 Возвращает Component
```

<a id="sym-888977"></a>

## UPCapCharacterActorFactory::GetDefaultActorClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 75 · function

```
UClass * UPCapCharacterActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

AST · строки 75–88

```
77 Если (AssetData.IsValid())
79   Если (UPCapCharacterDataAsset* CharacterDataAsset = Cast<UPCapCharacterDataAsset>(AssetData.GetAsset()))
81     Если (UClass* Class = CharacterDataAsset->CaptureCharacterClass.LoadSynchronous())
83       Возвращает Class
87 Возвращает nullptr
```

<a id="sym-888978"></a>

## UPCapCharacterActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 90 · function

```
bool UPCapCharacterActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 90–107

```
92 Если (AssetData.IsValid())
94   Если (UPCapCharacterDataAsset* CharacterDataAsset = Cast<UPCapCharacterDataAsset>(AssetData.GetAsset()))
96     Объявляет — const UClass* Class = CharacterDataAsset->CaptureCharacterClass.LoadSynchronous();
97     Объявляет — const USkeletalMesh* SkeletalMesh = CharacterDataAsset->SkeletalMesh.LoadSynchronous();
99     Если (Class && SkeletalMesh)
101       Возвращает true
105 Записывает в OutErrorMsg значение NSLOCTEXT("Performance Capture", "CanCreateActorFrom_PerformerAsset", "Asset does not contain valid Capture Character Class or Skeletal Mesh")
106 Возвращает false
```

<a id="sym-888979"></a>

## UPCapCharacterActorFactory::PostSpawnActor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 109 · function

```
void UPCapCharacterActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 109–140

```
111 Вызывает Super::PostSpawnActor(Asset, NewActor)
113 Объявляет — const UPCapCharacterDataAsset* CharacterAsset = Cast<UPCapCharacterDataAsset>(Asset);
114 Объявляет — ASkeletalMeshActor* AsSkeletalMeshActor = Cast<ASkeletalMeshActor>(NewActor);
116 Если (AsSkeletalMeshActor != nullptr && CharacterAsset != nullptr && !AsSkeletalMeshActor->IsA<ACapturePerformer>())
118   Объявляет — TObjectPtr<URetargetComponent> RetargetComponent = AsSkeletalMeshActor->GetComponentByClass<URetargetComponent>();
120   Если (RetargetComponent == nullptr)
122     Записывает в RetargetComponent значение Cast<URetargetComponent>(UE::PCapActorFactory::AddComponent(URetargetComponent::StaticClass(), AsSkeletalMeshActor))
125   Если (RetargetComponent != nullptr)
127     Объявляет — USkeletalMesh* CharacterMesh = CharacterAsset->SkeletalMesh.LoadSynchronous();
128     Вызывает AsSkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMeshAsset(CharacterMesh)
129     Вызывает RetargetComponent->SetRetargetAsset(Cast<UIKRetargeter>(CharacterAsset->Retargeter.LoadSynchronous()))
131     Если (SpawnedPerformerHandle.IsSet())
133       Объявляет — ACapturePerformer* SourcePerformer = Cast<ACapturePerformer>(ActorElementDataUtil::GetActorFromHandle(SpawnedPerformerHandle));
134       Записывает в RetargetComponent->SourcePerformer значение SourcePerformer
135       Вызывает AsSkeletalMeshActor->GetSkeletalMeshComponent()->SetReceivesDecals(false)
139 Вызывает SpawnedPerformerHandle.Release()
```

<a id="sym-888980"></a>

## UPCapCharacterActorFactory::PlaceAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 142 · function

```
TArray<FTypedElementHandle> UPCapCharacterActorFactory::PlaceAsset(const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 142–177

```
144 Объявляет — TArray<FTypedElementHandle> PlacedActorHandles;
145 Объявляет — FActorSpawnParameters SpawnParams;
146 Записывает в SpawnParams.Name значение InPlacementInfo.NameOverride
147 Записывает в SpawnParams.ObjectFlags значение InPlacementOptions.bIsCreatingPreviewElements ? EObjectFlags::RF_Transient : EObjectFlags::RF_Transactional
148 Записывает в SpawnParams.bTemporaryEditorActor значение InPlacementOptions.bIsCreatingPreviewElements
150 Объявляет — AActor* NewActor = CreateActor(InPlacementInfo.AssetToPlace.GetAsset(), InPlacementInfo.PreferredLevel.Get(), InPlacementInfo.FinalizedTransform, SpawnParams);
151 Если (NewActor)
153   Вызывает PlacedActorHandles.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(NewActor))
156   Если (InPlacementOptions.bIsCreatingPreviewElements)
158     Вызывает NewActor->SetActorEnableCollision(false)
163 Объявляет — const UPCapCharacterDataAsset* CharacterData = Cast<UPCapCharacterDataAsset>(InPlacementInfo.AssetToPlace.GetAsset());
165 Если ( UPCapPerformerDataAsset* PerformerDataAsset = CharacterData->SourcePerformerAsset.LoadSynchronous())
167   Объявляет — UE::AssetPlacementUtil::FExtraPlaceAssetOptions PlacementOptions;
168   Объявляет — TArray<FTypedElementHandle> NewPerformerHandles = PlaceAssetInCurrentLevel(PerformerDataAsset, PlacementOptions);
169   Вызывает PlacedActorHandles.Append(NewPerformerHandles)
170   Если (!NewPerformerHandles.IsEmpty())
173     Записывает в SpawnedPerformerHandle значение NewPerformerHandles[0]
176 Возвращает PlacedActorHandles
```

<a id="sym-888981"></a>

## UPCapPerformerActorFactory::GetDefaultActorClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 182 · function

```
UClass * UPCapPerformerActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

AST · строки 182–195

```
184 Если (AssetData.IsValid())
186   Если (UPCapPerformerDataAsset* PerformerDataAsset = Cast<UPCapPerformerDataAsset>(AssetData.GetAsset()))
188     Если (UClass* Class = PerformerDataAsset->PerformerActorClass.LoadSynchronous())
190       Возвращает Class
194 Возвращает nullptr
```

<a id="sym-888982"></a>

## UPCapPerformerActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 197 · function

```
bool UPCapPerformerActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 197–214

```
199 Если (AssetData.IsValid())
201   Если (UPCapPerformerDataAsset* PerformerDataAsset = Cast<UPCapPerformerDataAsset>(AssetData.GetAsset()))
203     Объявляет — const UClass* Class = PerformerDataAsset->PerformerActorClass.LoadSynchronous();
204     Объявляет — const USkeletalMesh* BaseSkeletalMesh = PerformerDataAsset->BaseSkeletalMesh.LoadSynchronous();
205     Объявляет — const USkeletalMesh* ProportionedMesh = PerformerDataAsset->PerformerProportionedMesh.LoadSynchronous();
206     Если (Class && (BaseSkeletalMesh || ProportionedMesh))
208       Возвращает true
212 Записывает в OutErrorMsg значение NSLOCTEXT("Performance Capture", "CanCreateActorFrom_Asset", "Asset is missing a a valid Capture Performer Class or Skeletal Meshes")
213 Возвращает false
```

<a id="sym-888983"></a>

## UPCapPerformerActorFactory::PostSpawnActor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 216 · function

```
void UPCapPerformerActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 216–253

```
218 Вызывает Super::PostSpawnActor(Asset, NewActor)
220 Если (ACapturePerformer* NewPerformer = Cast<ACapturePerformer>(NewActor))
222   Объявляет — UPCapPerformerDataAsset* PerformerDataAsset = Cast<UPCapPerformerDataAsset>(Asset);
223   Если (PerformerDataAsset)
225     Если (USkeletalMesh* PerformerScaledMesh = PerformerDataAsset->PerformerProportionedMesh.LoadSynchronous())
227       Вызывает NewPerformer->SetMocapMesh(PerformerScaledMesh)
229     Если (!PerformerDataAsset->PerformerProportionedMesh.IsValid() && PerformerDataAsset->BaseSkeletalMesh.IsValid())
231       Объявляет — USkeletalMesh* PerformerBaseMesh = PerformerDataAsset->BaseSkeletalMesh.LoadSynchronous();
232       Вызывает NewPerformer->SetMocapMesh(PerformerBaseMesh)
235     Вызывает NewPerformer->SetLiveLinkSubject(PerformerDataAsset->LiveLinkSubject)
236     Вызывает NewActor->SetActorLabel(PerformerDataAsset->PerformerName.ToString(), false)
238     Если (USkeletalMeshComponent* PerformerSkelMeshComponent = NewPerformer->GetSkeletalMeshComponent())
240       Вызывает PerformerSkelMeshComponent->SetReceivesDecals(false)
242       Если (UMaterialInterface* SkelMeshMaterial = NewPerformer->GetSkeletalMeshComponent()->GetMaterial(0))
244         Объявляет — UMaterialInstanceDynamic* DynamicMaterial = PerformerSkelMeshComponent->CreateDynamicMaterialInstance( 0, SkelMeshMaterial);
246         Вызывает PerformerSkelMeshComponent->SetMaterial(0, DynamicMaterial)
247         Вызывает DynamicMaterial->ClearParameterValues()
248         Вызывает DynamicMaterial->SetVectorParameterValue(FName(TEXT("PerformerColor")), PerformerDataAsset->PerformerColor)
```

<a id="sym-888984"></a>

## UPCapPropActorFactory::GetDefaultActorClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 258 · function

```
UClass * UPCapPropActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

AST · строки 258–287

```
260 Если (AssetData.IsValid())
262   Если (UPCapPropDataAsset* PropDataAsset = Cast<UPCapPropDataAsset>(AssetData.GetAsset()))
264     Если (UClass* CustomClass = PropDataAsset->CustomPropClass.Get())
266       Возвращает CustomClass
269     Если (PropDataAsset->PropSkeletalMesh.IsValid())
271       Если (UClass* SkeletalMeshClass = ASkeletalMeshActor::StaticClass())
273         Возвращает SkeletalMeshClass
277     Если (PropDataAsset->PropStaticMesh.IsValid())
279       Если (UClass* StaticMeshClass = AStaticMeshActor::StaticClass())
281         Возвращает StaticMeshClass
286 Возвращает nullptr
```

<a id="sym-888985"></a>

## UPCapPropActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 289 · function

```
bool UPCapPropActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 289–308

```
291 Если (AssetData.IsValid())
293   Если (UPCapPropDataAsset* PropDataAsset = Cast<UPCapPropDataAsset>(AssetData.GetAsset()))
295     Объявляет — const UStaticMesh* StaticMesh = PropDataAsset->PropStaticMesh.LoadSynchronous();
296     Объявляет — const USkeletalMesh* SkeletalMesh = PropDataAsset->PropSkeletalMesh.LoadSynchronous();
296     Операция — ;
297     Объявляет — const UClass* CustomProp = PropDataAsset->CustomPropClass.LoadSynchronous();
298     Объявляет — const UClass* PropComponent = PropDataAsset->PropComponentClass.LoadSynchronous();
300     Если ((SkeletalMesh || StaticMesh || CustomProp) && PropComponent )
302       Возвращает true
306 Записывает в OutErrorMsg значение NSLOCTEXT("Performance Capture", "CanCreateActorFrom_PropAsset", "Asset does not contain valid Static Mesh or Skeletal Mesh")
307 Возвращает false
```

<a id="sym-888986"></a>

## UPCapPropActorFactory::PostSpawnActor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.cpp, строка 310 · function

```
void UPCapPropActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST с фрагментами · строки 310–396

```
312 Вызывает Super::PostSpawnActor(Asset, NewActor)
314 Если (NewActor && Asset)
316   Если (UPCapPropDataAsset* PropDataAsset = Cast<UPCapPropDataAsset>(Asset))
318     Если (AStaticMeshActor* NewStaticMeshProp = Cast<AStaticMeshActor>(NewActor))
320       Если (UStaticMesh* StaticMesh = PropDataAsset->PropStaticMesh.LoadSynchronous())
322         Вызывает NewStaticMeshProp->GetStaticMeshComponent()->SetStaticMesh(PropDataAsset->PropStaticMesh.LoadSynchronous())
323         Вызывает NewStaticMeshProp->GetStaticMeshComponent()->SetReceivesDecals(false)
324         Если (PropDataAsset->PropName.IsValid())
326           Вызывает NewStaticMeshProp->SetActorLabel(PropDataAsset->PropName.ToString(), false)
328         Иначе
330           Вызывает NewStaticMeshProp->SetActorLabel(PropDataAsset->GetName(), false)
333       Вызывает NewStaticMeshProp->SetActorHiddenInGame(PropDataAsset->bHiddenInGame)
336     Если (ASkeletalMeshActor* NewSkeletalMeshProp = Cast<ASkeletalMeshActor>(NewActor))
338       Если (USkeletalMesh* SkeletalMesh = PropDataAsset->PropSkeletalMesh.LoadSynchronous())
340         Вызывает NewSkeletalMeshProp->GetSkeletalMeshComponent()->SetSkeletalMeshAsset(PropDataAsset->PropSkeletalMesh.LoadSynchronous())
341         Вызывает NewSkeletalMeshProp->GetSkeletalMeshComponent()->SetReceivesDecals(false)
342         Если (PropDataAsset->PropName.IsValid())
344           Вызывает NewSkeletalMeshProp->SetActorLabel(PropDataAsset->PropName.ToString(), false)
346         Иначе
348           Вызывает NewSkeletalMeshProp->SetActorLabel(PropDataAsset->GetName(), false)
352       Вызывает NewSkeletalMeshProp->SetActorHiddenInGame(PropDataAsset->bHiddenInGame)
355     Если (NewActor->HasAnyFlags(RF_Transient) != true && NewActor->GetClass()!= (PropDataAsset->CustomPropClass.Get()))
357       Объявляет — USubobjectDataSubsystem* SubSystem = GEngine->GetEngineSubsystem<USubobjectDataSubsystem>();
358       Объявляет — TObjectPtr<UPCapPropComponent> NewPropComponent = Cast<UPCapPropComponent>(NewActor->GetComponentByClass(UPCapPropComponent::StaticClass()));
359       Если (!NewPropComponent)
361         Объявляет — TArray<FSubobjectDataHandle> Handles;
362         Вызывает SubSystem->GatherSubobjectData(NewActor, Handles)
364         Объявляет — FSubobjectDataHandle Handle = Handles[0];
366         Объявляет — FAddNewSubobjectParams NewObjectParams;
368         Записывает в NewObjectParams.ParentHandle значение Handle
369         Записывает в NewObjectParams.NewClass значение PropDataAsset->PropComponentClass.Get()
370         Записывает в NewObjectParams.bConformTransformToParent значение true
372         Объявляет — FText FailureReason;
373         Объявляет — FSubobjectDataHandle NewPropComponentHandle = SubSystem->AddNewSubobject(NewObjectParams, FailureReason);
376       Вызывает UE_LOGF(LogPCap, Display, "New PCap Prop Component added to %ls", *NewActor->GetActorLabel())
382     Вызывает NewActor->SetActorLabel(PropDataAsset->PropName.ToString(), false)
384     Если (UPCapPropComponent* PropComponent = Cast<UPCapPropComponent>(NewActor->GetComponentByClass(UPCapPropComponent::StaticClass())))
386       Вызывает PropComponent->SetLiveLinkSubject(PropDataAsset->LiveLinkSubject)
387       Вызывает PropComponent->SetOffsetTransform(PropDataAsset->PropOffsetTransform)
388       Записывает в PropComponent->SpawningDataAsset значение FAssetData(PropDataAsset).PackageName
390     Иначе
392       Вызывает UE_LOGF(LogPCap, Display, "Prop spawned from data asset with no valid PcapProp component. %ls", *NewActor->GetActorLabel())
```

<a id="sym-888987"></a>

## UPCapCharacterActorFactory::GetDefaultActorClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 25 · prototype

```
UClass * UPCapCharacterActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0889.md#sym-888977)

Комментарий исходника

```
Initialize NewActorClass if necessary, and return that class.
```

<a id="sym-888988"></a>

## UPCapCharacterActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 27 · prototype

```
bool UPCapCharacterActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0889.md#sym-888978)

<a id="sym-888989"></a>

## UPCapCharacterActorFactory::PostSpawnActor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 29 · prototype

```
void UPCapCharacterActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0889.md#sym-888979)

<a id="sym-888990"></a>

## UPCapCharacterActorFactory::PlaceAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 31 · prototype

```
TArray<FTypedElementHandle> UPCapCharacterActorFactory::PlaceAsset(const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-0889.md#sym-888980)

<a id="sym-888991"></a>

## UPCapPerformerActorFactory::GetDefaultActorClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 40 · prototype

```
UClass * UPCapPerformerActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0889.md#sym-888981)

Комментарий исходника

```
Initialize NewActorClass if necessary, and return that class.
```

<a id="sym-888992"></a>

## UPCapPerformerActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 42 · prototype

```
bool UPCapPerformerActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0889.md#sym-888982)

<a id="sym-888993"></a>

## UPCapPerformerActorFactory::PostSpawnActor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 44 · prototype

```
void UPCapPerformerActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0889.md#sym-888983)

<a id="sym-888994"></a>

## UPCapPropActorFactory::GetDefaultActorClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 54 · prototype

```
UClass * UPCapPropActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0889.md#sym-888984)

Комментарий исходника

```
Initialize NewActorClass if necessary, and return that class.
```

<a id="sym-888995"></a>

## UPCapPropActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 56 · prototype

```
bool UPCapPropActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0889.md#sym-888985)

<a id="sym-888996"></a>

## UPCapPropActorFactory::PostSpawnActor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapActorFactory.h, строка 58 · prototype

```
void UPCapPropActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0889.md#sym-888986)

<a id="sym-888997"></a>

## UAssetDefinition_PerformerDataAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 16 · function

```
const FSlateBrush * UAssetDefinition_PerformerDataAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 16–19

```
18 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassIcon.PCapPerformerDataAsset")
```

<a id="sym-888998"></a>

## UAssetDefinition_PerformerDataAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 21 · function

```
const FSlateBrush * UAssetDefinition_PerformerDataAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 21–24

```
23 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassThumbnail.PCapPerformerDataAsset")
```

<a id="sym-888999"></a>

## UAssetDefinition_CharacterDataAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 30 · function

```
const FSlateBrush * UAssetDefinition_CharacterDataAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 30–33

```
32 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassIcon.PCapCharacterDataAsset")
```

<a id="sym-889000"></a>

## UAssetDefinition_CharacterDataAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 35 · function

```
const FSlateBrush * UAssetDefinition_CharacterDataAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 35–38

```
37 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassThumbnail.PCapCharacterDataAsset")
```

