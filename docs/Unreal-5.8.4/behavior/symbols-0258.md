# Записи 257001–258000

[По модулям](README.md) · [Предыдущий том](symbols-0257.md) · [Следующий том](symbols-0259.md)

<a id="sym-257001"></a>

## vr::COpenVRDriverContext::VRDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3649 · function

```
DriverHandle_t VR_CALLTYPE vr::COpenVRDriverContext::VRDriverHandle()
```

AST · строки 3649–3652

```
3651 Возвращает VRDriverContext()->GetDriverHandle()
```

<a id="sym-257002"></a>

## vr::COpenVRDriverContext::VRDriverManager

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3654 · function

```
IVRDriverManager * vr::COpenVRDriverContext::VRDriverManager()
```

AST · строки 3654–3662

```
3656 Если ( !m_pVRDriverManager )
3658   Объявляет — EVRInitError eError;
3659   Записывает в m_pVRDriverManager значение (IVRDriverManager *)VRDriverContext()->GetGenericInterface( IVRDriverManager_Version, &eError )
3661 Возвращает m_pVRDriverManager
```

<a id="sym-257003"></a>

## vr::COpenVRDriverContext::VRResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3664 · function

```
IVRResources * vr::COpenVRDriverContext::VRResources()
```

AST · строки 3664–3672

```
3666 Если ( !m_pVRResources )
3668   Объявляет — EVRInitError eError;
3669   Записывает в m_pVRResources значение (IVRResources *)VRDriverContext()->GetGenericInterface( IVRResources_Version, &eError )
3671 Возвращает m_pVRResources
```

<a id="sym-257004"></a>

## vr::COpenVRDriverContext::VRDriverInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3674 · function

```
IVRDriverInput * vr::COpenVRDriverContext::VRDriverInput()
```

AST · строки 3674–3682

```
3676 Если ( !m_pVRDriverInput )
3678   Объявляет — EVRInitError eError;
3679   Записывает в m_pVRDriverInput значение (IVRDriverInput *)VRDriverContext()->GetGenericInterface( IVRDriverInput_Version, &eError )
3681 Возвращает m_pVRDriverInput
```

<a id="sym-257005"></a>

## vr::COpenVRDriverContext::VRIOBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3684 · function

```
IVRIOBuffer * vr::COpenVRDriverContext::VRIOBuffer()
```

AST · строки 3684–3692

```
3686 Если ( !m_pVRIOBuffer )
3688   Объявляет — EVRInitError eError;
3689   Записывает в m_pVRIOBuffer значение (IVRIOBuffer *)VRDriverContext()->GetGenericInterface( IVRIOBuffer_Version, &eError )
3691 Возвращает m_pVRIOBuffer
```

<a id="sym-257006"></a>

## vr::COpenVRDriverContext::VRDriverSpatialAnchors

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3694 · function

```
IVRDriverSpatialAnchors * vr::COpenVRDriverContext::VRDriverSpatialAnchors()
```

AST · строки 3694–3702

```
3696 Если ( !m_pVRDriverSpatialAnchors )
3698   Объявляет — EVRInitError eError;
3699   Записывает в m_pVRDriverSpatialAnchors значение (IVRDriverSpatialAnchors *)VRDriverContext()->GetGenericInterface( IVRDriverSpatialAnchors_Version, &eError )
3701 Возвращает m_pVRDriverSpatialAnchors
```

<a id="sym-257007"></a>

## vr::OpenVRInternal_ModuleServerDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3721 · function

```
COpenVRDriverContext & vr::OpenVRInternal_ModuleServerDriverContext()
```

Границы Ctags · строки 3721–3725

```
3723 Объявляет — static void *ctx[sizeof( COpenVRDriverContext ) / sizeof( void * )];
3724 Возвращает *(COpenVRDriverContext *)ctx
```

<a id="sym-257008"></a>

## vr::VRSettings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3727 · function

```
IVRSettings * VR_CALLTYPE vr::VRSettings()
```

AST · строки 3727–3727

```
3727 Возвращает OpenVRInternal_ModuleServerDriverContext().VRSettings()
```

<a id="sym-257009"></a>

## vr::VRPropertiesRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3728 · function

```
IVRProperties * VR_CALLTYPE vr::VRPropertiesRaw()
```

AST · строки 3728–3728

```
3728 Возвращает OpenVRInternal_ModuleServerDriverContext().VRPropertiesRaw()
```

<a id="sym-257010"></a>

## vr::VRProperties

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3729 · function

```
CVRPropertyHelpers * VR_CALLTYPE vr::VRProperties()
```

AST · строки 3729–3729

```
3729 Возвращает OpenVRInternal_ModuleServerDriverContext().VRProperties()
```

<a id="sym-257011"></a>

## vr::VRHiddenArea

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3730 · function

```
CVRHiddenAreaHelpers * VR_CALLTYPE vr::VRHiddenArea()
```

AST · строки 3730–3730

```
3730 Возвращает OpenVRInternal_ModuleServerDriverContext().VRHiddenArea()
```

<a id="sym-257012"></a>

## vr::VRDriverLog

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3731 · function

```
IVRDriverLog * VR_CALLTYPE vr::VRDriverLog()
```

AST · строки 3731–3731

```
3731 Возвращает OpenVRInternal_ModuleServerDriverContext().VRDriverLog()
```

<a id="sym-257013"></a>

## vr::VRServerDriverHost

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3732 · function

```
IVRServerDriverHost * VR_CALLTYPE vr::VRServerDriverHost()
```

AST · строки 3732–3732

```
3732 Возвращает OpenVRInternal_ModuleServerDriverContext().VRServerDriverHost()
```

<a id="sym-257014"></a>

## vr::VRWatchdogHost

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3733 · function

```
IVRWatchdogHost * VR_CALLTYPE vr::VRWatchdogHost()
```

AST · строки 3733–3733

```
3733 Возвращает OpenVRInternal_ModuleServerDriverContext().VRWatchdogHost()
```

<a id="sym-257015"></a>

## vr::VRCompositorDriverHost

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3734 · function

```
IVRCompositorDriverHost * VR_CALLTYPE vr::VRCompositorDriverHost()
```

AST · строки 3734–3734

```
3734 Возвращает OpenVRInternal_ModuleServerDriverContext().VRCompositorDriverHost()
```

<a id="sym-257016"></a>

## vr::VRDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3735 · function

```
DriverHandle_t VR_CALLTYPE vr::VRDriverHandle()
```

AST · строки 3735–3735

```
3735 Возвращает OpenVRInternal_ModuleServerDriverContext().VRDriverHandle()
```

<a id="sym-257017"></a>

## vr::VRDriverManager

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3736 · function

```
IVRDriverManager * VR_CALLTYPE vr::VRDriverManager()
```

AST · строки 3736–3736

```
3736 Возвращает OpenVRInternal_ModuleServerDriverContext().VRDriverManager()
```

<a id="sym-257018"></a>

## vr::VRResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3737 · function

```
IVRResources * VR_CALLTYPE vr::VRResources()
```

AST · строки 3737–3737

```
3737 Возвращает OpenVRInternal_ModuleServerDriverContext().VRResources()
```

<a id="sym-257019"></a>

## vr::VRDriverInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3738 · function

```
IVRDriverInput * VR_CALLTYPE vr::VRDriverInput()
```

AST · строки 3738–3738

```
3738 Возвращает OpenVRInternal_ModuleServerDriverContext().VRDriverInput()
```

<a id="sym-257020"></a>

## vr::VRIOBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3739 · function

```
IVRIOBuffer * VR_CALLTYPE vr::VRIOBuffer()
```

AST · строки 3739–3739

```
3739 Возвращает OpenVRInternal_ModuleServerDriverContext().VRIOBuffer()
```

<a id="sym-257021"></a>

## vr::VRDriverSpatialAnchors

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3740 · function

```
IVRDriverSpatialAnchors * VR_CALLTYPE vr::VRDriverSpatialAnchors()
```

AST · строки 3740–3740

```
3740 Возвращает OpenVRInternal_ModuleServerDriverContext().VRDriverSpatialAnchors()
```

<a id="sym-257022"></a>

## vr::COpenVRDriverContext::Clear

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3742 · function

```
void vr::COpenVRDriverContext::Clear()
```

AST · строки 3742–3755

```
3744 Записывает в m_pVRSettings значение nullptr
3745 Записывает в m_pVRProperties значение nullptr
3746 Записывает в m_pVRServerDriverHost значение nullptr
3747 Записывает в m_pVRWatchdogHost значение nullptr
3748 Записывает в m_pVRCompositorDriverHost значение nullptr
3749 Записывает в m_pVRDriverLog значение nullptr
3750 Записывает в m_pVRDriverManager значение nullptr
3751 Записывает в m_pVRResources значение nullptr
3752 Записывает в m_pVRDriverInput значение nullptr
3753 Записывает в m_pVRIOBuffer значение nullptr
3754 Записывает в m_pVRDriverSpatialAnchors значение nullptr
```

<a id="sym-257023"></a>

## vr::COpenVRDriverContext::InitServer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3757 · function

```
EVRInitError vr::COpenVRDriverContext::InitServer()
```

AST · строки 3757–3768

```
3759 Вызывает Clear()
3760 Если ( !VRServerDriverHost() || !VRSettings() || !VRProperties() || !VRDriverLog() || !VRDriverManager() || !VRResources() )
3766   Возвращает VRInitError_Init_InterfaceNotFound
3767 Возвращает VRInitError_None
```

<a id="sym-257024"></a>

## vr::COpenVRDriverContext::InitWatchdog

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3770 · function

```
EVRInitError vr::COpenVRDriverContext::InitWatchdog()
```

AST · строки 3770–3778

```
3772 Вызывает Clear()
3773 Если ( !VRWatchdogHost() || !VRSettings() || !VRDriverLog() )
3776   Возвращает VRInitError_Init_InterfaceNotFound
3777 Возвращает VRInitError_None
```

<a id="sym-257025"></a>

## vr::COpenVRDriverContext::InitCompositor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3780 · function

```
EVRInitError vr::COpenVRDriverContext::InitCompositor()
```

AST · строки 3780–3791

```
3782 Вызывает Clear()
3783 Если ( !VRCompositorDriverHost() || !VRSettings() || !VRProperties() || !VRDriverLog() || !VRDriverManager() || !VRResources() )
3789   Возвращает VRInitError_Init_InterfaceNotFound
3790 Возвращает VRInitError_None
```

<a id="sym-257026"></a>

## vr::InitServerDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3793 · function

```
EVRInitError vr::InitServerDriverContext(IVRDriverContext * pContext)
```

AST · строки 3793–3797

```
3795 Записывает в VRDriverContext() значение pContext
3796 Возвращает OpenVRInternal_ModuleServerDriverContext().InitServer()
```

<a id="sym-257027"></a>

## vr::InitWatchdogDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3799 · function

```
EVRInitError vr::InitWatchdogDriverContext(IVRDriverContext * pContext)
```

AST · строки 3799–3803

```
3801 Записывает в VRDriverContext() значение pContext
3802 Возвращает OpenVRInternal_ModuleServerDriverContext().InitWatchdog()
```

<a id="sym-257028"></a>

## vr::InitCompositorDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3805 · function

```
EVRInitError vr::InitCompositorDriverContext(IVRDriverContext * pContext)
```

AST · строки 3805–3809

```
3807 Записывает в VRDriverContext() значение pContext
3808 Возвращает OpenVRInternal_ModuleServerDriverContext().InitCompositor()
```

<a id="sym-257029"></a>

## vr::CleanupDriverContext

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_driver.h, строка 3811 · function

```
void vr::CleanupDriverContext()
```

AST · строки 3811–3815

```
3813 Записывает в VRDriverContext() значение nullptr
3814 Вызывает OpenVRInternal_ModuleServerDriverContext().Clear()
```

<a id="sym-257030"></a>

## UE::LocalizableMessageTextInterop::TextIdToMessageKey

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 10 · function

```
bool UE::LocalizableMessageTextInterop::TextIdToMessageKey(const FTextId & TextId,FString & OutMessageKey)
```

AST · строки 10–39

```
12 Если (TextId.IsEmpty())
14   Возвращает false
17 Объявляет — FString Namespace = TextId.GetNamespace().ToString();
18 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
20   Записывает в Namespace значение TextNamespaceUtil::StripPackageNamespace(Namespace)
23 Если (Namespace.IsEmpty())
26   Вызывает TextId.GetKey().ToString(OutMessageKey)
27   Возвращает true
31 Вызывает Namespace.ReplaceInline(TEXT(","), TEXT("\\,"))
33 Объявляет — FString Key = TextId.GetKey().ToString();
34 Вызывает Key.ReplaceInline(TEXT(","), TEXT("\\,"))
37 Записывает в OutMessageKey значение FString::Printf(TEXT("~%s,%s"), *Namespace, *Key)
38 Возвращает true
```

<a id="sym-257031"></a>

## UE::LocalizableMessageTextInterop::MessageKeyToTextId

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 41 · function

```
bool UE::LocalizableMessageTextInterop::MessageKeyToTextId(const FString & MessageKey,FTextId & OutTextId)
```

AST · строки 41–66

```
43 Если (MessageKey.IsEmpty())
45   Возвращает false
49 Если (MessageKey[0] == TEXT('~'))
51   Объявляет — FString Namespace;
52   Объявляет — FString Key;
53   Если (MessageKey.Split(TEXT(","), &Namespace, &Key))
55     Вызывает Namespace.RemoveAt(1, EAllowShrinking::No)
56     Вызывает Namespace.ReplaceInline(TEXT("\\,"), TEXT(","))
57     Вызывает Key.ReplaceInline(TEXT("\\,"), TEXT(","))
58     Записывает в OutTextId значение FTextId(Namespace, Key)
59     Возвращает true
64 Записывает в OutTextId значение FTextId(FTextKey(), MessageKey)
65 Возвращает true
```

<a id="sym-257032"></a>

## FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 69 · prototype

```
FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257033"></a>

## FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 70 · function

```
FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry(const FString & InKey,const FInstancedStruct & InValue)
```

AST · строки 70–70

```
70 Инициализирует — : Key(InKey), Value(InValue)
70 Пустое тело функции.
```

<a id="sym-257034"></a>

## FLocalizableMessageParameterEntry::~FLocalizableMessageParameterEntry

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 71 · prototype

```
FLocalizableMessageParameterEntry::~FLocalizableMessageParameterEntry()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257035"></a>

## FLocalizableMessageParameterEntry::operator ==

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 73 · function

```
bool FLocalizableMessageParameterEntry::operator ==(const FLocalizableMessageParameterEntry & Other) const
```

AST · строки 73–77

```
75 Возвращает Key == Other.Key && Value == Other.Value
```

<a id="sym-257036"></a>

## FLocalizableMessage::FLocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 79 · prototype

```
FLocalizableMessage::FLocalizableMessage()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257037"></a>

## FLocalizableMessage::~FLocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 80 · prototype

```
FLocalizableMessage::~FLocalizableMessage()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257038"></a>

## FLocalizableMessage::operator ==

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessage.cpp, строка 82 · function

```
bool FLocalizableMessage::operator ==(const FLocalizableMessage & Other) const
```

AST · строки 82–87

```
84 Возвращает Key == Other.Key && DefaultText == Other.DefaultText && Substitutions == Other.Substitutions
```

<a id="sym-257039"></a>

## FLocalizableMessageModule::StartupModule

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageModule.cpp, строка 13 · prototype

```
void FLocalizableMessageModule::StartupModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257042)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-257040"></a>

## FLocalizableMessageModule::ShutdownModule

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageModule.cpp, строка 14 · prototype

```
void FLocalizableMessageModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257043)

<a id="sym-257041"></a>

## FLocalizableMessageModule::GetLocalizableMessageProcessor

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageModule.cpp, строка 16 · function

```
FLocalizableMessageProcessor & FLocalizableMessageModule::GetLocalizableMessageProcessor()
```

Границы Ctags · строки 16–16

```
16 Возвращает LocalizableMessageProcessor
```

<a id="sym-257042"></a>

## FLocalizableMessageModule::StartupModule

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageModule.cpp, строка 23 · function

```
void FLocalizableMessageModule::StartupModule()
```

Передаёт управление LocalizableMessageTypes::RegisterTypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает LocalizableMessageTypes::RegisterTypes()
```

<a id="sym-257043"></a>

## FLocalizableMessageModule::ShutdownModule

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageModule.cpp, строка 28 · function

```
void FLocalizableMessageModule::ShutdownModule()
```

Передаёт управление LocalizableMessageTypes::UnregisterTypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает LocalizableMessageTypes::UnregisterTypes()
```

<a id="sym-257044"></a>

## ILocalizableMessageModule::Get

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageModule.cpp, строка 33 · function

```
ILocalizableMessageModule & ILocalizableMessageModule::Get()
```

Границы Ctags с фрагментами · строки 33–38

```
35 Объявляет — ILocalizableMessageModule* VerseModule;
36 Операция — UE_AUTORTFM_OPEN{ VerseModule = &FModuleManager::LoadModuleChecked<FLocalizableMessageModule>(TEXT("LocalizableMessage")); }
37 Возвращает *VerseModule
```

<a id="sym-257045"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageProcessor.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogLocalizableMessageProcessor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-257046"></a>

## LocalizableMessageProcessor::GetTextFormatFlags

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageProcessor.cpp, строка 19 · function

```
ETextFormatFlags LocalizableMessageProcessor::GetTextFormatFlags()
```

AST · строки 19–24

```
21 Возвращает bAllowTextArgumentModifiers ? ETextFormatFlags::Default : (ETextFormatFlags::Default & ~ETextFormatFlags::EvaluateArgumentModifiers)
```

<a id="sym-257047"></a>

## FLocalizableMessageProcessor::FLocalizableMessageProcessor

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageProcessor.cpp, строка 28 · function

```
FLocalizableMessageProcessor::FLocalizableMessageProcessor()
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-257048"></a>

## FLocalizableMessageProcessor::~FLocalizableMessageProcessor

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageProcessor.cpp, строка 33 · function

```
FLocalizableMessageProcessor::~FLocalizableMessageProcessor()
```

AST · строки 33–36

```
35 Вызывает ensure(LocalizeValueMapping.IsEmpty())
```

<a id="sym-257049"></a>

## FLocalizableMessageProcessor::Localize

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageProcessor.cpp, строка 38 · function

```
FText FLocalizableMessageProcessor::Localize(const FLocalizableMessage & Message,const FLocalizationContext & Context)
```

AST · строки 38–86

```
40 Объявляет — FFormatNamedArguments FormatArguments;
41 Перебор — for (const FLocalizableMessageParameterEntry& Substitution : Message.Substitutions)
43   Если (ensure(Substitution.Value.IsValid()))
45     Если (const LocalizeValueFnc* Functor = LocalizeValueMapping.Find(Substitution.Value.GetScriptStruct()->GetFName()))
47       Объявляет — FFormatArgumentValue SubstitutionResult = (*Functor)(Substitution.Value, Context);
48       Вызывает FormatArguments.Add(Substitution.Key, MoveTemp(SubstitutionResult))
50     Иначе
52       Вызывает ensureMsgf(false, TEXT("Localization type %s not registered in Localization Processor."), *Substitution.Value.GetScriptStruct()->GetFName().ToString())
55   Иначе
57     Вызывает ensureMsgf(false, TEXT("Message contained null substitution."))
62 Объявляет — FText LocalizedText;
63 Если (!Message.IsEmpty())
65   Объявляет — FTextId TextId;
66   Если (UE::LocalizableMessageTextInterop::MessageKeyToTextId(Message.Key, TextId))
68     Записывает в LocalizedText значение FText::AsLocalizable_Advanced(TextId.GetNamespace(), TextId.GetKey(), Message.DefaultText)
70   Иначе
72     Записывает в LocalizedText значение FText::AsCultureInvariant(Message.DefaultText)
76 Если (FormatArguments.Num() > 0)
78   Объявляет — const bool bIsLocalized = !LocalizedText.ToString().Equals(Message.DefaultText);
79   Объявляет — FTextFormat LocalizedTextFormat(LocalizedText, LocalizableMessageProcessor::GetTextFormatFlags() | (bIsLocalized ? ETextFormatFlags::EvaluateArgumentModifiers : ETextFormatFlags::None));
80   Записывает в LocalizedText значение FText::Format(LocalizedTextFormat, FormatArguments)
83 Вызывает UE_LOGF(LogLocalizableMessageProcessor, VeryVerbose, "Localized Text: [%ls]", *LocalizedText.ToString())
85 Возвращает LocalizedText
```

<a id="sym-257050"></a>

## FLocalizableMessageProcessor::UnregisterLocalizableTypes

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageProcessor.cpp, строка 88 · function

```
void FLocalizableMessageProcessor::UnregisterLocalizableTypes(FScopedRegistrations & ScopedRegistrations)
```

AST · строки 88–96

```
90 Перебор — for (const FName& Registration : ScopedRegistrations.Registrations)
92   Вызывает LocalizeValueMapping.Remove(Registration)
95 Вызывает ScopedRegistrations.Registrations.Reset()
```

<a id="sym-257051"></a>

## LocalizableMessageTypes::Int_LocalizeValue

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageTypes.cpp, строка 14 · function

```
FFormatArgumentValue LocalizableMessageTypes::Int_LocalizeValue(const FLocalizableMessageParameterInt & Localizable,const FLocalizationContext & LocalizationContext)
```

AST · строки 14–20

```
16 Объявляет — FCulturePtr LocaleOverride = LocalizationContext.GetLocaleOverride();
17 Возвращает LocaleOverride ? FFormatArgumentValue(FText::AsNumber(Localizable.Value, nullptr, LocalizationContext.GetLocaleOverride())) : FFormatArgumentValue(Localizable.Value)
```

<a id="sym-257052"></a>

## LocalizableMessageTypes::Float_LocalizeValue

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageTypes.cpp, строка 21 · function

```
FFormatArgumentValue LocalizableMessageTypes::Float_LocalizeValue(const FLocalizableMessageParameterFloat & Localizable,const FLocalizationContext & LocalizationContext)
```

AST · строки 21–27

```
23 Объявляет — FCulturePtr LocaleOverride = LocalizationContext.GetLocaleOverride();
24 Возвращает LocaleOverride ? FFormatArgumentValue(FText::AsNumber(Localizable.Value, nullptr, LocalizationContext.GetLocaleOverride())) : FFormatArgumentValue(Localizable.Value)
```

<a id="sym-257053"></a>

## LocalizableMessageTypes::String_LocalizeValue

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageTypes.cpp, строка 28 · function

```
FFormatArgumentValue LocalizableMessageTypes::String_LocalizeValue(const FLocalizableMessageParameterString & Localizable,const FLocalizationContext & LocalizationContext)
```

Возвращает результат FText::AsCultureInvariant с аргументами Localizable.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FText::AsCultureInvariant(Localizable.Value)
```

<a id="sym-257054"></a>

## LocalizableMessageTypes::Message_LocalizeValue

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageTypes.cpp, строка 32 · function

```
FFormatArgumentValue LocalizableMessageTypes::Message_LocalizeValue(const FLocalizableMessageParameterMessage & Localizable,const FLocalizationContext & LocalizationContext)
```

AST · строки 32–38

```
34 Объявляет — ILocalizableMessageModule& LocalizableMessageModule = ILocalizableMessageModule::Get();
35 Объявляет — FLocalizableMessageProcessor& Processor = LocalizableMessageModule.GetLocalizableMessageProcessor();
37 Возвращает Processor.Localize(Localizable.Value, LocalizationContext)
```

<a id="sym-257055"></a>

## LocalizableMessageTypes::RegisterTypes

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageTypes.cpp, строка 41 · function

```
void LocalizableMessageTypes::RegisterTypes()
```

AST · строки 41–50

```
43 Объявляет — ILocalizableMessageModule& LocalizableMessageModule = ILocalizableMessageModule::Get();
44 Объявляет — FLocalizableMessageProcessor& Processor = LocalizableMessageModule.GetLocalizableMessageProcessor();
46 Вызывает Processor.RegisterLocalizableType<FLocalizableMessageParameterInt>(&Int_LocalizeValue,RegisteredLocalizationTypes)
47 Вызывает Processor.RegisterLocalizableType<FLocalizableMessageParameterFloat>(&Float_LocalizeValue,RegisteredLocalizationTypes)
48 Вызывает Processor.RegisterLocalizableType<FLocalizableMessageParameterString>(&String_LocalizeValue, RegisteredLocalizationTypes)
49 Вызывает Processor.RegisterLocalizableType<FLocalizableMessageParameterMessage>(&Message_LocalizeValue, RegisteredLocalizationTypes)
```

<a id="sym-257056"></a>

## LocalizableMessageTypes::UnregisterTypes

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Private/LocalizableMessageTypes.cpp, строка 52 · function

```
void LocalizableMessageTypes::UnregisterTypes()
```

AST · строки 52–58

```
54 Объявляет — ILocalizableMessageModule& LocalizableMessageModule = ILocalizableMessageModule::Get();
55 Объявляет — FLocalizableMessageProcessor& Processor = LocalizableMessageModule.GetLocalizableMessageProcessor();
57 Вызывает Processor.UnregisterLocalizableTypes(RegisteredLocalizationTypes)
```

<a id="sym-257057"></a>

## ILocalizableMessageModule::Get

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/ILocalizableMessageModule.h, строка 14 · prototype

```
UE_API ILocalizableMessageModule & ILocalizableMessageModule::Get()
```

[Разбор связанной реализации](symbols-0258.md#sym-257044)

<a id="sym-257058"></a>

## ILocalizableMessageModule::GetLocalizableMessageProcessor

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/ILocalizableMessageModule.h, строка 16 · prototype

```
FLocalizableMessageProcessor & ILocalizableMessageModule::GetLocalizableMessageProcessor()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257059"></a>

## UE::LocalizableMessageTextInterop::TextIdToMessageKey

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 19 · prototype

```
bool UE::LocalizableMessageTextInterop::TextIdToMessageKey(const FTextId & TextId,FString & OutMessageKey)
```

[Разбор связанной реализации](symbols-0258.md#sym-257030)

Комментарий исходника

```
Attempt to convert the given FText ID to a string that can be used as a FLocalizableMessage key.
@return True if the conversion was possible, or false if it failed.
```

<a id="sym-257060"></a>

## UE::LocalizableMessageTextInterop::MessageKeyToTextId

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 25 · prototype

```
bool UE::LocalizableMessageTextInterop::MessageKeyToTextId(const FString & MessageKey,FTextId & OutTextId)
```

[Разбор связанной реализации](symbols-0258.md#sym-257031)

Комментарий исходника

```
Attempt to convert the given FLocalizableMessage key into a FText ID.
@return True if the conversion was possible, or false if it failed.
```

<a id="sym-257061"></a>

## FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 36 · prototype

```
UE_API FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry()
```

[Разбор связанной реализации](symbols-0258.md#sym-257032)

<a id="sym-257062"></a>

## FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 37 · prototype

```
UE_API FLocalizableMessageParameterEntry::FLocalizableMessageParameterEntry(const FString & InKey,const FInstancedStruct & InValue)
```

[Разбор связанной реализации](symbols-0258.md#sym-257033)

<a id="sym-257063"></a>

## FLocalizableMessageParameterEntry::~FLocalizableMessageParameterEntry

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 38 · prototype

```
UE_API FLocalizableMessageParameterEntry::~FLocalizableMessageParameterEntry()
```

[Разбор связанной реализации](symbols-0258.md#sym-257034)

<a id="sym-257064"></a>

## FLocalizableMessageParameterEntry::operator ==

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 40 · prototype

```
UE_API bool FLocalizableMessageParameterEntry::operator ==(const FLocalizableMessageParameterEntry & Other) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257035)

<a id="sym-257065"></a>

## FLocalizableMessageParameterEntry::operator !=

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 41 · function

```
bool FLocalizableMessageParameterEntry::operator !=(const FLocalizableMessageParameterEntry & Other) const
```

AST · строки 41–44

```
43 Возвращает !(*this == Other)
```

<a id="sym-257066"></a>

## FLocalizableMessage::FLocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 58 · prototype

```
UE_API FLocalizableMessage::FLocalizableMessage()
```

[Разбор связанной реализации](symbols-0258.md#sym-257036)

<a id="sym-257067"></a>

## FLocalizableMessage::~FLocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 59 · prototype

```
UE_API FLocalizableMessage::~FLocalizableMessage()
```

[Разбор связанной реализации](symbols-0258.md#sym-257037)

<a id="sym-257068"></a>

## FLocalizableMessage::operator ==

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 60 · prototype

```
UE_API bool FLocalizableMessage::operator ==(const FLocalizableMessage & Other) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257038)

<a id="sym-257069"></a>

## FLocalizableMessage::Reset

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 62 · function

```
void FLocalizableMessage::Reset()
```

AST · строки 62–67

```
64 Вызывает Key.Reset()
65 Вызывает DefaultText.Reset()
66 Вызывает Substitutions.Reset()
```

<a id="sym-257070"></a>

## FLocalizableMessage::operator !=

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 69 · function

```
bool FLocalizableMessage::operator !=(const FLocalizableMessage & Other) const
```

AST · строки 69–72

```
71 Возвращает !(*this == Other)
```

<a id="sym-257071"></a>

## FLocalizableMessage::IsEmpty

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessage.h, строка 74 · function

```
bool FLocalizableMessage::IsEmpty() const
```

AST · строки 74–77

```
76 Возвращает Key.IsEmpty() && DefaultText.IsEmpty()
```

<a id="sym-257072"></a>

## FLocalizableMessageProcessor::FScopedRegistrations::FScopedRegistrations

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 23 · prototype

```
FLocalizableMessageProcessor::FScopedRegistrations::FScopedRegistrations()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257073"></a>

## FLocalizableMessageProcessor::FScopedRegistrations::~FScopedRegistrations

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 24 · function

```
FLocalizableMessageProcessor::FScopedRegistrations::~FScopedRegistrations()
```

AST · строки 24–24

```
24 Вызывает ensure(Registrations.Num() == 0)
```

<a id="sym-257074"></a>

## FLocalizableMessageProcessor::FLocalizableMessageProcessor

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 29 · prototype

```
FLocalizableMessageProcessor::FLocalizableMessageProcessor()
```

[Разбор связанной реализации](symbols-0258.md#sym-257047)

<a id="sym-257075"></a>

## FLocalizableMessageProcessor::~FLocalizableMessageProcessor

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 30 · prototype

```
FLocalizableMessageProcessor::~FLocalizableMessageProcessor()
```

[Разбор связанной реализации](symbols-0258.md#sym-257048)

<a id="sym-257076"></a>

## FLocalizableMessageProcessor::Localize

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 32 · prototype

```
FText FLocalizableMessageProcessor::Localize(const FLocalizableMessage & Message,const FLocalizationContext & Context)
```

[Разбор связанной реализации](symbols-0258.md#sym-257049)

<a id="sym-257077"></a>

## FLocalizableMessageProcessor::RegisterLocalizableType

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 35 · function

```
void FLocalizableMessageProcessor::RegisterLocalizableType(const TFunction<FFormatArgumentValue (const UserType &,const FLocalizationContext &)> & LocalizeValueFunctor,FScopedRegistrations & ScopedRegistrations)
```

AST · строки 35–45

```
37 Объявляет — auto FncLocalizeValue = [LocalizeValueFunctor](const FInstancedStruct& Localizable, const FLocalizationContext& LocalizationContext) { return LocalizeValueFunctor(Localizable.Get<UserType>(), LocalizationContext); };
42 Объявляет — FName UserId = UserType::StaticStruct()->GetFName();
43 Вызывает LocalizeValueMapping.Add(UserId, FncLocalizeValue)
44 Вызывает ScopedRegistrations.Registrations.Add(UserId)
```

<a id="sym-257078"></a>

## FLocalizableMessageProcessor::RegisterLocalizableType::__anon7b1aa40a0102

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 38 · function

```
FLocalizableMessageProcessor::RegisterLocalizableType::__anon7b1aa40a0102(const FInstancedStruct& Localizable, const FLocalizationContext& LocalizationContext)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [LocalizeValueFunctor]
39 Возвращает LocalizeValueFunctor(Localizable.Get<UserType>(), LocalizationContext)
```

<a id="sym-257079"></a>

## FLocalizableMessageProcessor::UnregisterLocalizableTypes

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 47 · prototype

```
void FLocalizableMessageProcessor::UnregisterLocalizableTypes(FScopedRegistrations & ScopedRegistrations)
```

[Разбор связанной реализации](symbols-0258.md#sym-257050)

<a id="sym-257080"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageProcessor.h, строка 55 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLocalizableMessageProcessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-257081"></a>

## LocalizableMessageTypes::RegisterTypes

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageTypes.h, строка 9 · prototype

```
void LocalizableMessageTypes::RegisterTypes()
```

[Разбор связанной реализации](symbols-0258.md#sym-257055)

<a id="sym-257082"></a>

## LocalizableMessageTypes::UnregisterTypes

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizableMessageTypes.h, строка 10 · prototype

```
void LocalizableMessageTypes::UnregisterTypes()
```

[Разбор связанной реализации](symbols-0258.md#sym-257056)

<a id="sym-257083"></a>

## FLocalizationContext::FLocalizationContext

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizationContext.h, строка 11 · prototype

```
FLocalizationContext::FLocalizationContext()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257084"></a>

## FLocalizationContext::FLocalizationContext

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizationContext.h, строка 12 · function

```
FLocalizationContext::FLocalizationContext(const UObject * InWorldContext,FCulturePtr InLanguageOverride=nullptr,FCulturePtr InLocaleOverride=nullptr)
```

AST · строки 12–16

```
13 Инициализирует — : WorldContext(InWorldContext) , LanguageOverride(MoveTemp(InLanguageOverride)) , LocaleOverride(MoveTemp(InLocaleOverride))
16 Пустое тело функции.
```

<a id="sym-257085"></a>

## FLocalizationContext::GetLanguageOverride

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizationContext.h, строка 20 · function

```
FCulturePtr FLocalizationContext::GetLanguageOverride() const
```

AST · строки 20–23

```
22 Возвращает LanguageOverride
```

<a id="sym-257086"></a>

## FLocalizationContext::GetLocaleOverride

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessage/Public/LocalizationContext.h, строка 25 · function

```
FCulturePtr FLocalizationContext::GetLocaleOverride() const
```

Выбирает возвращаемое выражение по условию LocaleOverride. При истинном условии вычисляется LocaleOverride, при ложном — LanguageOverride.

AST · строки 25–30

```
27 Возвращает LocaleOverride ? LocaleOverride : LanguageOverride
```

<a id="sym-257087"></a>

## ULocalizableMessageLibrary::Conv_LocalizableMessageToText

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Private/LocalizableMessageLibrary.cpp, строка 13 · function

```
FText ULocalizableMessageLibrary::Conv_LocalizableMessageToText(UObject * WorldContextObject,const FLocalizableMessage & Message)
```

AST · строки 13–18

```
15 Объявляет — FLocalizationContext LocContext(WorldContextObject);
16 Объявляет — FLocalizableMessageProcessor& Processor = ILocalizableMessageModule::Get().GetLocalizableMessageProcessor();
17 Возвращает Processor.Localize(Message, LocContext)
```

<a id="sym-257088"></a>

## ULocalizableMessageLibrary::EqualEqual_LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Private/LocalizableMessageLibrary.cpp, строка 20 · function

```
bool ULocalizableMessageLibrary::EqualEqual_LocalizableMessage(const FLocalizableMessage & A,const FLocalizableMessage & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 20–23

```
22 Возвращает A == B
```

<a id="sym-257089"></a>

## ULocalizableMessageLibrary::IsEmpty_LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Private/LocalizableMessageLibrary.cpp, строка 25 · function

```
bool ULocalizableMessageLibrary::IsEmpty_LocalizableMessage(const FLocalizableMessage & Message)
```

Возвращает результат Message.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Message.IsEmpty()
```

<a id="sym-257090"></a>

## ULocalizableMessageLibrary::Reset_LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Private/LocalizableMessageLibrary.cpp, строка 30 · function

```
void ULocalizableMessageLibrary::Reset_LocalizableMessage(FLocalizableMessage & Message)
```

Передаёт управление Message.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Message.Reset()
```

<a id="sym-257091"></a>

## ULocalizableMessageLibrary::Conv_LocalizableMessageToText

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Public/LocalizableMessageLibrary.h, строка 23 · prototype

```
FText ULocalizableMessageLibrary::Conv_LocalizableMessageToText(UObject * WorldContextObject,const FLocalizableMessage & Message)
```

[Разбор связанной реализации](symbols-0258.md#sym-257087)

Комментарий исходника

```
Conversion function from LocalizableMessage to FText.
```

<a id="sym-257092"></a>

## ULocalizableMessageLibrary::EqualEqual_LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Public/LocalizableMessageLibrary.h, строка 29 · prototype

```
bool ULocalizableMessageLibrary::EqualEqual_LocalizableMessage(const FLocalizableMessage & A,const FLocalizableMessage & B)
```

[Разбор связанной реализации](symbols-0258.md#sym-257088)

Комментарий исходника

```
Returns true if the Localizable Messages are equal (A == B)
```

<a id="sym-257093"></a>

## ULocalizableMessageLibrary::IsEmpty_LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Public/LocalizableMessageLibrary.h, строка 35 · prototype

```
bool ULocalizableMessageLibrary::IsEmpty_LocalizableMessage(const FLocalizableMessage & Message)
```

[Разбор связанной реализации](symbols-0258.md#sym-257089)

Комментарий исходника

```
Returns true if the message is empty
```

<a id="sym-257094"></a>

## ULocalizableMessageLibrary::Reset_LocalizableMessage

Plugins/Experimental/LocalizableMessage/Source/LocalizableMessageBlueprint/Public/LocalizableMessageLibrary.h, строка 41 · prototype

```
void ULocalizableMessageLibrary::Reset_LocalizableMessage(FLocalizableMessage & Message)
```

[Разбор связанной реализации](symbols-0258.md#sym-257090)

Комментарий исходника

```
Resets the Localizable Message
```

<a id="sym-257095"></a>

## ILowLevelNetTrace::~ILowLevelNetTrace

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/ILowLevelNetTrace.h, строка 13 · prototype

```
ILowLevelNetTrace::~ILowLevelNetTrace()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257096"></a>

## ILowLevelNetTrace::UpdateSnapshot

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/ILowLevelNetTrace.h, строка 15 · prototype

```
bool ILowLevelNetTrace::UpdateSnapshot(FLowLevelNetTraceSnapshot & OutSnapshot)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257097"></a>

## FLowLevelNetTraceModule::StartupModule

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 24 · function

```
void FLowLevelNetTraceModule::StartupModule()
```

AST · строки 24–29

```
26 Вызывает LowLevelNetTrace.Reset(new FPlatformLowLevelNetTrace())
27 Вызывает UpdateStatistics()
28 Вызывает StartThread()
```

<a id="sym-257098"></a>

## FLowLevelNetTraceModule::ShutdownModule

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 31 · function

```
void FLowLevelNetTraceModule::ShutdownModule()
```

AST · строки 31–35

```
33 Вызывает StopThread()
34 Вызывает LowLevelNetTrace.Reset()
```

<a id="sym-257099"></a>

## FLowLevelNetTraceModule::GetSnapshot

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 37 · function

```
bool FLowLevelNetTraceModule::GetSnapshot(FLowLevelNetTraceSnapshot & OutSnapshot)
```

AST · строки 37–41

```
39 Записывает в OutSnapshot значение CachedNetworkSnapshot.load()
40 Возвращает true
```

<a id="sym-257100"></a>

## FLowLevelNetTraceModule::UpdateStatistics

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 45 · function

```
void FLowLevelNetTraceModule::UpdateStatistics()
```

AST · строки 45–58

```
48 Объявляет — FLowLevelNetTraceSnapshot NewSnapshot;
49 Если (LowLevelNetTrace->UpdateSnapshot(NewSnapshot))
52   Вызывает TRACE_COUNTER_SET(LowLevelNetTrace_UploadMbps, NewSnapshot.UploadMbps)
53   Вызывает TRACE_COUNTER_SET(LowLevelNetTrace_DownloadMbps, NewSnapshot.DownloadMbps)
56   Вызывает CachedNetworkSnapshot.exchange(NewSnapshot)
```

<a id="sym-257101"></a>

## FLowLevelNetTraceModule::StartThread

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 60 · function

```
void FLowLevelNetTraceModule::StartThread()
```

AST · строки 60–65

```
62 Вызывает check(!Thread.IsValid())
63 Записывает в ThreadStopEvent значение FPlatformProcess::GetSynchEventFromPool(true)
64 Вызывает Thread.Reset( FRunnableThread::Create(this, TEXT("LowLevelLowLevelNetTrace"), 0, TPri_Lowest) )
```

<a id="sym-257102"></a>

## FLowLevelNetTraceModule::StopThread

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 67 · function

```
void FLowLevelNetTraceModule::StopThread()
```

AST · строки 67–75

```
69 Если (Thread.IsValid())
71   Вызывает Thread.Reset()
72   Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadStopEvent)
73   Записывает в ThreadStopEvent значение nullptr
```

<a id="sym-257103"></a>

## FLowLevelNetTraceModule::Run

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 78 · function

```
uint32 FLowLevelNetTraceModule::Run()
```

AST · строки 78–86

```
81 Цикл с условием — while(!ThreadStopEvent->Wait(1000))
83   Вызывает UpdateStatistics()
85 Возвращает 0
```

<a id="sym-257104"></a>

## FLowLevelNetTraceModule::Stop

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 88 · function

```
void FLowLevelNetTraceModule::Stop()
```

Передаёт управление ThreadStopEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает ThreadStopEvent->Trigger()
```

<a id="sym-257105"></a>

## FLowLevelNetTraceModule::GetSnapshot

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Private/LowLevelNetTraceModule.cpp, строка 105 · function

```
bool FLowLevelNetTraceModule::GetSnapshot(FLowLevelNetTraceSnapshot & OutSnapshot)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-257106"></a>

## ILowLevelNetTraceModule::Get

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Public/LowLevelNetTraceModule.h, строка 23 · function

```
ILowLevelNetTraceModule & ILowLevelNetTraceModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<ILowLevelNetTraceModule>("LowLevelNetTrace")
```

<a id="sym-257107"></a>

## ILowLevelNetTraceModule::IsAvailable

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Public/LowLevelNetTraceModule.h, строка 28 · function

```
bool ILowLevelNetTraceModule::IsAvailable()
```

AST · строки 28–31

```
30 Возвращает FModuleManager::Get().IsModuleLoaded("LowLevelNetTrace")
```

<a id="sym-257108"></a>

## ILowLevelNetTraceModule::GetSnapshot

Plugins/Experimental/LowLevelNetTrace/Source/LowLevelNetTrace/Public/LowLevelNetTraceModule.h, строка 33 · prototype

```
bool ILowLevelNetTraceModule::GetSnapshot(FLowLevelNetTraceSnapshot & OutSnapshot)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257109"></a>

## UMediaStream::GetSourcePropertyName

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 16 · function

```
FName UMediaStream::GetSourcePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMediaStream, Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает GET_MEMBER_NAME_CHECKED(UMediaStream, Source)
```

<a id="sym-257110"></a>

## UMediaStream::GetPlayerPropertyName

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 21 · function

```
FName UMediaStream::GetPlayerPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMediaStream, PlayerObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает GET_MEMBER_NAME_CHECKED(UMediaStream, PlayerObject)
```

<a id="sym-257111"></a>

## UMediaStream::HasValidSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 26 · function

```
bool UMediaStream::HasValidSource() const
```

Возвращает результат UMediaStreamSourceBlueprintLibrary::IsValidMediaSource с аргументами Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UMediaStreamSourceBlueprintLibrary::IsValidMediaSource(Source)
```

<a id="sym-257112"></a>

## UMediaStream::GetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 31 · function

```
const FMediaStreamSource & UMediaStream::GetSource() const
```

Границы Ctags · строки 31–34

```
33 Возвращает Source
```

<a id="sym-257113"></a>

## UMediaStream::ResolveSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 36 · function

```
const FMediaStreamSource & UMediaStream::ResolveSource() const
```

Границы Ctags · строки 36–47

```
38 Если (UMediaStreamProxyPlayer* ProxyPlayer = Cast<UMediaStreamProxyPlayer>(PlayerObject))
40   Если (UMediaStream* ProxyStream = ProxyPlayer->GetSourceStream())
42     Возвращает ProxyStream->ResolveSource()
46 Возвращает Source
```

<a id="sym-257114"></a>

## UMediaStream::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 49 · function

```
bool UMediaStream::SetSource(const FMediaStreamSource & InSource)
```

AST · строки 49–72

```
51 Если (bIsApplyingSource)
54   Вызывает UE_LOGF(LogMediaStream, Warning, "UMediaStream::SetSource ignored: called recursively from a delegate handler running inside another SetSource. " "Stream=\"%ls\", AttemptedSource={Scheme=%ls, Path=\"%ls\", Object=\"%ls\"}.", *GetPathName(), *InSource.Scheme.ToString(), *InSource.Path, *GetNameSafe(InSource.Object))
61   Возвращает false
64 Если (Source == InSource)
66   Возвращает true
69 Записывает в Source значение InSource
71 Возвращает ApplySource()
```

<a id="sym-257115"></a>

## UMediaStream::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 74 · function

```
TScriptInterface<IMediaStreamPlayer> UMediaStream::GetPlayer() const
```

AST · строки 74–77

```
76 Возвращает PlayerObject
```

<a id="sym-257116"></a>

## UMediaStream::EnsurePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 79 · function

```
bool UMediaStream::EnsurePlayer(bool bInForceRecreatePlayer)
```

AST · строки 79–104

```
81 Если (bInForceRecreatePlayer)
83   Объявляет — FMediaStreamSource SourceTemp = Source;
84   Записывает в Source значение FMediaStreamSource()
86   Если (IsValid(PlayerObject))
88     Если (IMediaStreamPlayer* Player = Cast<IMediaStreamPlayer>(PlayerObject))
90       Вызывает Player->Deinitialize()
91       Вызывает Player->OnSourceChanged(Source)
92       Записывает в PlayerObject значение nullptr
96   Вызывает SetSource(SourceTemp)
98 Иначе
98   Если (!PlayerObject && UMediaStreamSourceBlueprintLibrary::IsValidMediaSource(Source))
100     Вызывает ApplySource()
103 Возвращает !!PlayerObject
```

<a id="sym-257117"></a>

## UMediaStream::GetOnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 106 · function

```
UMediaStream::FOnSourceChanged & UMediaStream::GetOnSourceChanged()
```

Границы Ctags · строки 106–109

```
108 Возвращает OnSourceChanged
```

<a id="sym-257118"></a>

## UMediaStream::GetOnPlayerChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 111 · function

```
UMediaStream::FOnPlayerChanged & UMediaStream::GetOnPlayerChanged()
```

Границы Ctags · строки 111–114

```
113 Возвращает OnPlayerChanged
```

<a id="sym-257119"></a>

## UMediaStream::GetOnPreSourceChange

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 116 · function

```
UMediaStream::FOnPreSourceChange & UMediaStream::GetOnPreSourceChange()
```

Границы Ctags · строки 116–119

```
118 Возвращает OnPreSourceChange
```

<a id="sym-257120"></a>

## UMediaStream::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 121 · function

```
void UMediaStream::Close()
```

AST · строки 121–124

```
123 Вызывает SetSource(FMediaStreamSource())
```

<a id="sym-257121"></a>

## UMediaStream::PreEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 127 · function

```
void UMediaStream::PreEditUndo()
```

AST · строки 127–132

```
129 Вызывает Super::PreEditUndo()
131 Записывает в Source_PreUndo значение Source
```

<a id="sym-257122"></a>

## UMediaStream::PostEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 134 · function

```
void UMediaStream::PostEditUndo()
```

AST · строки 134–142

```
136 Вызывает Super::PostEditUndo()
138 Если (Source_PreUndo != Source)
140   Вызывает ApplySource()
```

<a id="sym-257123"></a>

## UMediaStream::PostEditChangeProperty

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 144 · function

```
void UMediaStream::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 144–152

```
146 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
148 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMediaStream, Source))
150   Вызывает ApplySource()
```

<a id="sym-257124"></a>

## UMediaStream::PostDuplicate

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 155 · function

```
void UMediaStream::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 155–160

```
157 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
159 Вызывает ApplySource()
```

<a id="sym-257125"></a>

## UMediaStream::PostEditImport

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 162 · function

```
void UMediaStream::PostEditImport()
```

AST · строки 162–167

```
164 Вызывает Super::PostEditImport()
166 Вызывает ApplySource()
```

<a id="sym-257126"></a>

## UMediaStream::PostNetReceive

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 169 · function

```
void UMediaStream::PostNetReceive()
```

AST · строки 169–174

```
171 Вызывает Super::PostNetReceive()
173 Вызывает ApplySource()
```

<a id="sym-257127"></a>

## UMediaStream::BeginDestroy

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 176 · function

```
void UMediaStream::BeginDestroy()
```

AST · строки 176–189

```
178 Вызывает Super::BeginDestroy()
180 Записывает в Source значение FMediaStreamSource()
182 Если (IsValid(PlayerObject))
184   Если (IMediaStreamPlayer* Player = Cast<IMediaStreamPlayer>(PlayerObject))
186     Вызывает Player->Deinitialize()
```

<a id="sym-257128"></a>

## UMediaStream::GetProxyRate

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 191 · function

```
float UMediaStream::GetProxyRate() const
```

AST · строки 191–202

```
193 Если (IMediaStreamPlayer* MediaStreamPlayer = GetPlayer().GetInterface())
195   Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
197     Возвращает MediaPlayer->GetRate()
201 Возвращает 0.f
```

<a id="sym-257129"></a>

## UMediaStream::SetProxyRate

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 204 · function

```
bool UMediaStream::SetProxyRate(float Rate)
```

AST · строки 204–220

```
206 Если (IMediaStreamPlayer* MediaStreamPlayer = GetPlayer().GetInterface())
208   Если (MediaStreamPlayer->IsReadOnly())
210     Возвращает false
213   Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
215     Возвращает MediaPlayer->SetRate(Rate)
219 Возвращает false
```

<a id="sym-257130"></a>

## UMediaStream::IsExternalControlAllowed

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 222 · function

```
bool UMediaStream::IsExternalControlAllowed()
```

AST · строки 222–230

```
224 Если (IMediaStreamPlayer* MediaStreamPlayer = GetPlayer().GetInterface())
226   Возвращает !MediaStreamPlayer->IsReadOnly()
229 Возвращает false
```

<a id="sym-257131"></a>

## UMediaStream::GetCacheSettings

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 232 · function

```
const FMediaSourceCacheSettings & UMediaStream::GetCacheSettings() const
```

Границы Ctags · строки 232–236

```
234 Объявляет — static FMediaSourceCacheSettings DefaultCacheSetting = {/* Override */ false, /* Cache ahead */ 0.f};
235 Возвращает DefaultCacheSetting
```

<a id="sym-257132"></a>

## UMediaStream::ProxyGetMediaSourceFromIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 238 · function

```
UMediaSource * UMediaStream::ProxyGetMediaSourceFromIndex(int32 Index) const
```

AST · строки 238–253

```
240 Объявляет — const FMediaStreamSource& ResolvedSource = ResolveSource();
242 Если (UMediaPlaylist* Playlist = Cast<UMediaPlaylist>(ResolvedSource.Object))
244   Возвращает Playlist->Get(Index)
247 Если (Index != 0)
249   Возвращает nullptr
252 Возвращает Cast<UMediaSource>(ResolvedSource.Object)
```

<a id="sym-257133"></a>

## UMediaStream::ProxyGetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 255 · function

```
UMediaTexture * UMediaStream::ProxyGetMediaTexture(int32 LayerIndex,int32 TextureIndex)
```

AST · строки 255–263

```
257 Если (IMediaStreamPlayer* MediaStreamPlayer = GetPlayer().GetInterface())
259   Возвращает MediaStreamPlayer->GetMediaTexture()
262 Возвращает nullptr
```

<a id="sym-257134"></a>

## UMediaStream::ProxyReleaseMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 265 · function

```
void UMediaStream::ProxyReleaseMediaTexture(int32 LayerIndex,int32 TextureIndex)
```

AST · строки 265–268

```
266 Пустое тело функции.
```

<a id="sym-257135"></a>

## UMediaStream::ProxySetAspectRatio

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 270 · function

```
bool UMediaStream::ProxySetAspectRatio(UMediaPlayer * InMediaPlayer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–274

```
273 Возвращает false
```

<a id="sym-257136"></a>

## UMediaStream::ProxySetTextureBlend

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 276 · function

```
void UMediaStream::ProxySetTextureBlend(int32 LayerIndex,int32 TextureIndex,float Blend)
```

AST · строки 276–279

```
277 Пустое тело функции.
```

<a id="sym-257137"></a>

## UMediaStream::ApplySource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStream.cpp, строка 281 · function

```
bool UMediaStream::ApplySource()
```

AST · строки 281–350

```
283 Объявляет — TGuardValue<bool> ApplyingGuard(bIsApplyingSource, true);
285 Если (!UMediaStreamSourceBlueprintLibrary::IsValidMediaSource(Source))
287   Если (IsValid(PlayerObject))
289     Если (IMediaStreamPlayer* Player = Cast<IMediaStreamPlayer>(PlayerObject))
291       Вызывает Player->Deinitialize()
292       Вызывает Player->OnSourceChanged(Source)
296   Вызывает OnSourceChanged.Broadcast(this)
298   Возвращает false
301 Объявляет — const bool bIsProxyStream = IsValid(Source.Object) && (Source.Object->GetClass() == UMediaStream::StaticClass());
303 Если (!IsValid(PlayerObject))
305   Если (bIsProxyStream)
307     Записывает в PlayerObject значение NewObject<UMediaStreamProxyPlayer>(this)
309   Иначе
311     Записывает в PlayerObject значение NewObject<UMediaStreamLocalPlayer>(this)
314   Вызывает Cast<IMediaStreamPlayer>(PlayerObject)->OnCreated()
316 Иначе
318   Если (bIsProxyStream && !PlayerObject->IsA<UMediaStreamProxyPlayer>())
320     Если (UMediaStreamLocalPlayer* LocalPlayer = Cast<UMediaStreamLocalPlayer>(PlayerObject))
322       Вызывает LocalPlayer->Deinitialize()
325     Записывает в PlayerObject значение NewObject<UMediaStreamProxyPlayer>(this)
326     Вызывает Cast<IMediaStreamPlayer>(PlayerObject)->OnCreated()
328   Иначе
328     Если (!bIsProxyStream && !PlayerObject->IsA<UMediaStreamLocalPlayer>())
330       Если (UMediaStreamProxyPlayer* ProxyPlayer = Cast<UMediaStreamProxyPlayer>(PlayerObject))
332         Вызывает ProxyPlayer->Deinitialize()
335       Записывает в PlayerObject значение NewObject<UMediaStreamLocalPlayer>(this)
336       Вызывает Cast<IMediaStreamPlayer>(PlayerObject)->OnCreated()
340 Если (IMediaStreamPlayer* Player = Cast<IMediaStreamPlayer>(PlayerObject))
342   Вызывает OnPreSourceChange.Broadcast(this)
344   Вызывает Player->OnSourceChanged(Source)
347 Вызывает OnSourceChanged.Broadcast(this)
349 Возвращает true
```

<a id="sym-257138"></a>

## AMediaStreamActor::AMediaStreamActor

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamActor.cpp, строка 9 · function

```
AMediaStreamActor::AMediaStreamActor()
```

AST · строки 9–13

```
11 Записывает в MediaStreamComponent значение CreateDefaultSubobject<UMediaStreamComponent>(TEXT("MediaStreamComponent"))
12 Вызывает SetRootComponent(MediaStreamComponent)
```

<a id="sym-257139"></a>

## UE::MediaStream::Private::GetDefaultTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 22 · function

```
UTexture * UE::MediaStream::Private::GetDefaultTexture()
```

AST · строки 22–26

```
24 Объявляет — const TSoftObjectPtr<UTexture> StaticMeshPtr = TSoftObjectPtr<UTexture>(FSoftObjectPath(DefaultTexturePath));
25 Возвращает StaticMeshPtr.LoadSynchronous()
```

<a id="sym-257140"></a>

## UE::MediaStream::Private::GetBaseMaterial

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 28 · function

```
UMaterial * UE::MediaStream::Private::GetBaseMaterial()
```

AST · строки 28–32

```
30 Объявляет — const TSoftObjectPtr<UMaterial> StaticMeshPtr = TSoftObjectPtr<UMaterial>(FSoftObjectPath(BaseMaterialPath));
31 Возвращает StaticMeshPtr.LoadSynchronous()
```

<a id="sym-257141"></a>

## UE::MediaStream::Private::GetStaticMesh

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 34 · function

```
UStaticMesh * UE::MediaStream::Private::GetStaticMesh()
```

AST · строки 34–38

```
36 Объявляет — const TSoftObjectPtr<UStaticMesh> StaticMeshPtr = TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(StaticMeshPath));
37 Возвращает StaticMeshPtr.LoadSynchronous()
```

<a id="sym-257142"></a>

## UMediaStreamComponent::UMediaStreamComponent

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 41 · function

```
UMediaStreamComponent::UMediaStreamComponent()
```

AST · строки 41–46

```
43 Объявляет — using namespace UE::MediaStream::Private;
45 Записывает в MediaStream значение CreateDefaultSubobject<UMediaStream>("MediaStream")
```

<a id="sym-257143"></a>

## UMediaStreamComponent::PostInitProperties

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 48 · function

```
void UMediaStreamComponent::PostInitProperties()
```

AST · строки 48–57

```
50 Вызывает Super::PostInitProperties()
52 Вызывает SetStaticMesh(UE::MediaStream::Private::GetStaticMesh())
54 Вызывает MediaStream->GetOnSourceChanged().AddDynamic(this, &UMediaStreamComponent::OnSourceChanged)
56 Вызывает InitPlayer()
```

<a id="sym-257144"></a>

## UMediaStreamComponent::PostLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 59 · function

```
void UMediaStreamComponent::PostLoad()
```

AST · строки 59–64

```
61 Вызывает Super::PostLoad()
63 Вызывает InitPlayer()
```

<a id="sym-257145"></a>

## UMediaStreamComponent::PostNetReceive

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 66 · function

```
void UMediaStreamComponent::PostNetReceive()
```

AST · строки 66–71

```
68 Вызывает Super::PostNetReceive()
70 Вызывает InitPlayer()
```

<a id="sym-257146"></a>

## UMediaStreamComponent::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 73 · function

```
void UMediaStreamComponent::OnSourceChanged(UMediaStream * InMediaStream)
```

Передаёт управление InitPlayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает InitPlayer()
```

<a id="sym-257147"></a>

## UMediaStreamComponent::InitPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamComponent.cpp, строка 78 · function

```
void UMediaStreamComponent::InitPlayer()
```

AST · строки 78–113

```
80 Объявляет — using namespace UE::MediaStream::Private;
82 Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(MaterialInstance);
84 Если (!MID)
86   Записывает в MaterialInstance значение UMaterialInstanceDynamic::Create(GetBaseMaterial(), GetTransientPackage())
87   Записывает в MID значение Cast<UMaterialInstanceDynamic>(MaterialInstance)
90 Если (GetMaterial(0) != MaterialInstance)
92   Вызывает SetMaterial(0, MaterialInstance)
93   Вызывает MarkRenderStateDirty()
96 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface();
98 Если (!MediaStreamPlayer)
100   Вызывает MID->SetTextureParameterValue(TextureParameterName, GetDefaultTexture())
101   Завершает вызов без значения
104 Объявляет — UMediaTexture* MediaTexture = MediaStreamPlayer->GetMediaTexture();
106 Если (!MediaTexture)
108   Вызывает MID->SetTextureParameterValue(TextureParameterName, GetDefaultTexture())
109   Завершает вызов без значения
112 Вызывает MID->SetTextureParameterValue(TextureParameterName, MediaTexture)
```

<a id="sym-257148"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaStream)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-257149"></a>

## FMediaStreamModule::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 35 · function

```
FMediaStreamModule & FMediaStreamModule::Get()
```

Границы Ctags · строки 35–38

```
37 Возвращает FModuleManager::Get().GetModuleChecked<FMediaStreamModule>(UE_MODULE_NAME)
```

<a id="sym-257150"></a>

## FMediaStreamModule::CanOpenSourceOnLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 40 · function

```
bool FMediaStreamModule::CanOpenSourceOnLoad()
```

AST · строки 40–49

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Объявляет — using namespace UE::MediaStream;
45   Возвращает !GIsEditor || !bIsMapLoading || CVarAutoLoadMediaStreamsOnMapLoad.GetValueOnAnyThread()
46   Ветка препроцессора — #else
47     Возвращает true
```

<a id="sym-257151"></a>

## FMediaStreamModule::CanAutoplay

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 51 · function

```
bool FMediaStreamModule::CanAutoplay() const
```

AST · строки 51–60

```
53 Ветка препроцессора — #if WITH_EDITOR
54   Объявляет — using namespace UE::MediaStream;
56   Возвращает !GIsEditor || !bIsMapLoading || CVarAutoLoadMediaStreamsOnMapLoad.GetValueOnAnyThread()
57   Ветка препроцессора — #else
58     Возвращает true
```

<a id="sym-257152"></a>

## FMediaStreamModule::StartupModule

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 62 · function

```
void FMediaStreamModule::StartupModule()
```

AST · строки 62–81

```
64 Объявляет — FMediaStreamSchemeHandlerManager& SchemeHandlerManager = FMediaStreamSchemeHandlerManager::Get();
65 Вызывает SchemeHandlerManager.RegisterSchemeHandler<FMediaStreamFileSchemeHandler>()
66 Вызывает SchemeHandlerManager.RegisterSchemeHandler<FMediaStreamAssetSchemeHandler>()
67 Вызывает SchemeHandlerManager.RegisterSchemeHandler<FMediaStreamManagedSchemeHandler>()
68 Вызывает SchemeHandlerManager.RegisterSchemeHandler<FMediaStreamSubobjectSchemeHandler>()
70 Объявляет — FMediaStreamObjectHandlerManager& ObjectHandlerManager = FMediaStreamObjectHandlerManager::Get();
71 Вызывает ObjectHandlerManager.RegisterObjectHandler<FMediaStreamMediaPlaylistHandler>()
72 Вызывает ObjectHandlerManager.RegisterObjectHandler<FMediaStreamMediaSourceHandler>()
73 Вызывает ObjectHandlerManager.RegisterObjectHandler<FMediaStreamMediaStreamHandler>()
75 Ветка препроцессора — #if WITH_EDITOR
76   Записывает в bIsMapLoading значение false
78   Вызывает FEditorDelegates::OnMapLoad.AddRaw(this, &FMediaStreamModule::OnMapLoad)
79   Вызывает FEditorDelegates::OnMapOpened.AddRaw(this, &FMediaStreamModule::OnMapOpened)
```

<a id="sym-257153"></a>

## FMediaStreamModule::ShutdownModule

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 83 · function

```
void FMediaStreamModule::ShutdownModule()
```

AST · строки 83–105

```
85 Если (!UObjectInitialized())
87   Завершает вызов без значения
90 Объявляет — FMediaStreamSchemeHandlerManager& SchemeHandlerManager = FMediaStreamSchemeHandlerManager::Get();
91 Вызывает SchemeHandlerManager.UnregisterSchemeHandler<FMediaStreamAssetSchemeHandler>()
92 Вызывает SchemeHandlerManager.UnregisterSchemeHandler<FMediaStreamFileSchemeHandler>()
93 Вызывает SchemeHandlerManager.UnregisterSchemeHandler<FMediaStreamManagedSchemeHandler>()
94 Вызывает SchemeHandlerManager.UnregisterSchemeHandler<FMediaStreamSubobjectSchemeHandler>()
96 Объявляет — FMediaStreamObjectHandlerManager& ObjectHandlerManager = FMediaStreamObjectHandlerManager::Get();
97 Вызывает ObjectHandlerManager.UnregisterObjectHandler<FMediaStreamMediaPlaylistHandler>()
98 Вызывает ObjectHandlerManager.UnregisterObjectHandler<FMediaStreamMediaSourceHandler>()
99 Вызывает ObjectHandlerManager.UnregisterObjectHandler<FMediaStreamMediaStreamHandler>()
101 Ветка препроцессора — #if WITH_EDITOR
102   Вызывает FEditorDelegates::OnMapLoad.RemoveAll(this)
103   Вызывает FEditorDelegates::OnMapOpened.RemoveAll(this)
```

<a id="sym-257154"></a>

## FMediaStreamModule::OnMapLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 108 · function

```
void FMediaStreamModule::OnMapLoad(const FString & InFilename,FCanLoadMap & OutCanLoadMap)
```

AST · строки 108–115

```
111 Если (OutCanLoadMap.Get())
113   Записывает в bIsMapLoading значение true
```

<a id="sym-257155"></a>

## FMediaStreamModule::OnMapOpened

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 117 · function

```
void FMediaStreamModule::OnMapOpened(const FString & InFilename,bool bInTemplate)
```

Выполняет присваивание bIsMapLoading из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в bIsMapLoading значение false
```

<a id="sym-257156"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamModule.cpp, строка 123 · prototype

```
IMPLEMENT_MODULE(FMediaStreamModule,MediaStream)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-257157"></a>

## FMediaStreamObjectHandlerManager::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 16 · function

```
FMediaStreamObjectHandlerManager & FMediaStreamObjectHandlerManager::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static FMediaStreamObjectHandlerManager Manager;
19 Возвращает Manager
```

<a id="sym-257158"></a>

## FMediaStreamObjectHandlerManager::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 22 · function

```
bool FMediaStreamObjectHandlerManager::CanHandleObject(const UClass * InClass) const
```

AST · строки 22–31

```
24 Если (!IsValid(InClass))
26   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Class in FMediaStreamObjectHandlerManager::CanHandleObject")
27   Возвращает false
30 Возвращает GetHandler(InClass).IsValid()
```

<a id="sym-257159"></a>

## FMediaStreamObjectHandlerManager::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 33 · function

```
bool FMediaStreamObjectHandlerManager::CanHandleObject(const UObject * InObject) const
```

AST · строки 33–42

```
35 Если (!IsValid(InObject))
37   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Object in FMediaStreamObjectHandlerManager::CanHandleObject")
38   Возвращает false
41 Возвращает CanHandleObject(InObject->GetClass())
```

<a id="sym-257160"></a>

## FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 44 · function

```
UMediaPlayer * FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams) const
```

AST · строки 44–129

```
46 Если (!IsValid(InParams.MediaStream))
48   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer")
49   Возвращает nullptr
52 Если (!IsValid(InParams.Source))
54   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Object in FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer")
55   Возвращает nullptr
58 Если (InParams.CurrentPlayer)
60   Если (UMediaSource* MediaSource = Cast<UMediaSource>(InParams.Source))
62     Объявляет — const bool bIsValidPlayer = InParams.bCanOpenSource ? InParams.CurrentPlayer->OpenSourceWithOptions(MediaSource, UE::MediaStream::Utils::MakePlayerOptions(InParams.MediaStream)) : InParams.CurrentPlayer->CanPlaySource(MediaSource);
66     Если (bIsValidPlayer)
68       Возвращает InParams.CurrentPlayer
71   Иначе
71     Если (UMediaPlaylist* Playlist = Cast<UMediaPlaylist>(InParams.Source))
73       Объявляет — UMediaSource* FirstPlaylistEntry = Playlist->Get(0);
75       Если (InParams.bCanOpenSource)
79         Вызывает UE::MediaStream::Utils::BindMediaTextureToPlayer(InParams.MediaStream, InParams.CurrentPlayer)
82       Объявляет — const bool bIsValidPlayer = InParams.bCanOpenSource ? InParams.CurrentPlayer->OpenPlaylist(Playlist) : (!FirstPlaylistEntry || InParams.CurrentPlayer->CanPlaySource(FirstPlaylistEntry));
86       Если (bIsValidPlayer)
88         Возвращает InParams.CurrentPlayer
93 Если (TSharedPtr<IMediaStreamObjectHandler> Handler = GetHandler(InParams.Source->GetClass()))
95   Объявляет — UMediaPlayer* MediaPlayer = Handler->CreateOrUpdatePlayer(InParams);
97   Если (!MediaPlayer)
99     Вызывает UE_LOGF(LogMediaStream, Error, "Failed to create Media Player in FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer [%ls] [%ls]", *InParams.Source->GetClass()->GetName(), *InParams.Source->GetName())
100     Возвращает nullptr
103   Возвращает MediaPlayer
107 Если (!InParams.bCanOpenSource)
109   Вызывает UE_LOGF(LogMediaStream, Error, "Cannot use Media Assets Module to create player at the moment in FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer [%ls] [%ls]", *InParams.Source->GetClass()->GetName(), *InParams.Source->GetName())
110   Возвращает nullptr
113 Если (IMediaAssetsModule* MediaAssetsModule = FModuleManager::LoadModulePtr<IMediaAssetsModule>("MediaAssets"))
115   Объявляет — UObject* PlayerProxy = nullptr;
116   Объявляет — UMediaPlayer* MediaPlayer = MediaAssetsModule->GetPlayerFromObject(InParams.Source, PlayerProxy);
118   Если (!MediaPlayer)
120     Вызывает UE_LOGF(LogMediaStream, Error, "No player for Object in FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer [%ls] [%ls]", *InParams.Source->GetClass()->GetName(), *InParams.Source->GetName())
121     Возвращает nullptr
124   Возвращает MediaPlayer
127 Вызывает UE_LOGF(LogMediaStream, Error, "Unable to get Media Assets Module in FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer [%ls] [%ls]", *InParams.Source->GetClass()->GetName(), *InParams.Source->GetName())
128 Возвращает nullptr
```

<a id="sym-257161"></a>

## FMediaStreamObjectHandlerManager::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 131 · function

```
bool FMediaStreamObjectHandlerManager::HasObjectHandler(const UClass * InClass) const
```

AST · строки 131–140

```
133 Если (!IsValid(InClass))
135   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Class in FMediaStreamObjectHandlerManager::HasObjectHandler")
136   Возвращает false
139 Возвращает Handlers.Contains(InClass->GetFName())
```

<a id="sym-257162"></a>

## FMediaStreamObjectHandlerManager::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 142 · function

```
bool FMediaStreamObjectHandlerManager::HasObjectHandler(const UObject * InObject) const
```

AST · строки 142–151

```
144 Если (!IsValid(InObject))
146   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Object in FMediaStreamObjectHandlerManager::HasObjectHandler")
147   Возвращает false
150 Возвращает HasObjectHandler(InObject->GetClass())
```

<a id="sym-257163"></a>

## FMediaStreamObjectHandlerManager::GetHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 153 · function

```
TSharedPtr<IMediaStreamObjectHandler> FMediaStreamObjectHandlerManager::GetHandler(const UClass * InClass) const
```

AST · строки 153–166

```
155 Цикл — for (const UClass* Class = InClass; Class; Class = Class->GetSuperClass())
157   Объявляет — const FName ClassName = Class->GetFName();
159   Если (const TSharedRef<IMediaStreamObjectHandler>* HandlerPtr = Handlers.Find(ClassName))
161     Возвращает *HandlerPtr
165 Возвращает nullptr
```

<a id="sym-257164"></a>

## FMediaStreamObjectHandlerManager::RegisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 168 · function

```
bool FMediaStreamObjectHandlerManager::RegisterObjectHandler(const UClass * InClass,const TSharedRef<IMediaStreamObjectHandler> & InHandler)
```

AST · строки 168–186

```
170 Если (!IsValid(InClass))
172   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Class in FMediaStreamObjectHandlerManager::RegisterObjectHandler")
173   Возвращает false
176 Объявляет — const FName ClassName = InClass->GetFName();
178 Если (Handlers.Contains(ClassName))
180   Возвращает false
183 Вызывает Handlers.Add(ClassName, InHandler)
185 Возвращает true
```

<a id="sym-257165"></a>

## FMediaStreamObjectHandlerManager::UnregisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerManager.cpp, строка 188 · function

```
TSharedPtr<IMediaStreamObjectHandler> FMediaStreamObjectHandlerManager::UnregisterObjectHandler(const UClass * InClass)
```

AST · строки 188–207

```
190 Если (!IsValid(InClass))
192   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Class in FMediaStreamObjectHandlerManager::UnregisterObjectHandler")
193   Возвращает nullptr
196 Объявляет — const FName ClassName = InClass->GetFName();
198 Если (const TSharedRef<IMediaStreamObjectHandler>* HandlerPtr = Handlers.Find(ClassName))
200   Объявляет — TSharedRef<IMediaStreamObjectHandler> Handler = *HandlerPtr;
201   Вызывает Handlers.Remove(ClassName)
203   Возвращает Handler
206 Возвращает nullptr
```

<a id="sym-257166"></a>

## UMediaStreamObjectHandlerSubsystem::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerSubsystem.cpp, строка 11 · function

```
UMediaStreamObjectHandlerSubsystem * UMediaStreamObjectHandlerSubsystem::Get()
```

AST · строки 11–34

```
13 Если (!UObjectInitialized())
15   Вызывает UE_LOGF(LogMediaStream, Error, "UObject system not initialized in UMediaStreamObjectHandlerSubsystem::Get")
16   Возвращает nullptr
19 Если (!GEngine)
21   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid GEngine in UMediaStreamObjectHandlerSubsystem::Get")
22   Возвращает nullptr
25 Объявляет — UMediaStreamObjectHandlerSubsystem* ObjectHandlerSubsystem = GEngine->GetEngineSubsystem<UMediaStreamObjectHandlerSubsystem>();
27 Если (!ObjectHandlerSubsystem)
29   Вызывает UE_LOGF(LogMediaStream, Error, "Unable to find Media Source Object Handler Subsystem in UMediaStreamObjectHandlerSubsystem::Get")
30   Возвращает nullptr
33 Возвращает ObjectHandlerSubsystem
```

<a id="sym-257167"></a>

## UMediaStreamObjectHandlerSubsystem::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerSubsystem.cpp, строка 36 · function

```
bool UMediaStreamObjectHandlerSubsystem::CanHandleObject(const UClass * InClass) const
```

AST · строки 36–39

```
38 Возвращает FMediaStreamObjectHandlerManager::Get().CanHandleObject(InClass)
```

<a id="sym-257168"></a>

## UMediaStreamObjectHandlerSubsystem::CreateMediaPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerSubsystem.cpp, строка 41 · function

```
UMediaPlayer * UMediaStreamObjectHandlerSubsystem::CreateMediaPlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams) const
```

AST · строки 41–44

```
43 Возвращает FMediaStreamObjectHandlerManager::Get().CreateOrUpdatePlayer(InParams)
```

<a id="sym-257169"></a>

## UMediaStreamObjectHandlerSubsystem::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamObjectHandlerSubsystem.cpp, строка 46 · function

```
bool UMediaStreamObjectHandlerSubsystem::HasObjectHandler(const UClass * InClass) const
```

AST · строки 46–49

```
48 Возвращает FMediaStreamObjectHandlerManager::Get().HasObjectHandler(InClass)
```

<a id="sym-257170"></a>

## FMediaStreamPlayerConfig::operator ==

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamPlayerConfig.cpp, строка 11 · function

```
bool FMediaStreamPlayerConfig::operator ==(const FMediaStreamPlayerConfig & InOther) const
```

AST · строки 11–31

```
13 Возвращает bPlayOnOpen == InOther.bPlayOnOpen && TrackOptions.Video == InOther.TrackOptions.Video && TrackOptions.Audio == InOther.TrackOptions.Audio && TrackOptions.Caption == InOther.TrackOptions.Caption && TrackOptions.Metadata == InOther.TrackOptions.Metadata && TrackOptions.Script == InOther.TrackOptions.Script && TrackOptions.Subtitle == InOther.TrackOptions.Subtitle && TrackOptions.Text == InOther.TrackOptions.Text && bLooping == InOther.bLooping && Volume == InOther.Volume && PlaybackTimeRange == InOther.PlaybackTimeRange && Rate == InOther.Rate && TimeDelay == InOther.TimeDelay && bShuffle == InOther.bShuffle && CacheAhead == InOther.CacheAhead && CacheBehind == InOther.CacheBehind && CacheBehindGame == InOther.CacheBehindGame && bUseLocalCache == InOther.bUseLocalCache
```

<a id="sym-257171"></a>

## FMediaStreamPlayerConfig::CreateOptions

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamPlayerConfig.cpp, строка 33 · function

```
FMediaPlayerOptions FMediaStreamPlayerConfig::CreateOptions(const FTimespan & InStartTime,const TMap<FName,FVariant> & InCustomOptions) const
```

AST · строки 33–53

```
35 Объявляет — FMediaPlayerOptions Options;
36 Записывает в Options.Tracks значение TrackOptions
37 Записывает в Options.TrackSelection значение EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices
38 Записывает в Options.SeekTime значение InStartTime
39 Записывает в Options.SeekTimeType значение EMediaPlayerOptionSeekTimeType::RelativeToStartTime
40 Записывает в Options.PlayOnOpen значение bPlayOnOpen ? EMediaPlayerOptionBooleanOverride::Enabled : EMediaPlayerOptionBooleanOverride::Disabled
41 Записывает в Options.Loop значение bLooping ? EMediaPlayerOptionBooleanOverride::Enabled : EMediaPlayerOptionBooleanOverride::Disabled
46 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheEnabled(), FVariant(bUseLocalCache))
47 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead(), FVariant(static_cast<double>(CacheAhead)))
50 Вызывает Options.InternalCustomOptions.Append(InCustomOptions)
52 Возвращает Options
```

<a id="sym-257172"></a>

## FMediaStreamPlayerConfig::ApplyConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamPlayerConfig.cpp, строка 55 · function

```
void FMediaStreamPlayerConfig::ApplyConfig(UMediaPlayer & InMediaPlayer) const
```

AST · строки 55–142

```
57 Записывает в InMediaPlayer.PlayOnOpen значение bPlayOnOpen ? 1 : 0
59 Объявляет — auto SetTrack = [&InMediaPlayer](EMediaPlayerTrack InTrack, int32 InTrackIndex) { if (const int32 TrackCount = InMediaPlayer.GetNumTracks(InTrack)) { const int32 ClampedTrackIndex = FMath::Clamp(InTrackIndex, 0, TrackCount - 1); if (InMediaPlayer.GetSelectedTrack(InTrack) != ClampedTrackIndex) { InMediaPlayer.SelectTrack(InTrack, ClampedTrackIndex); } } };
72 Вызывает SetTrack(EMediaPlayerTrack::Video, TrackOptions.Video)
73 Вызывает SetTrack(EMediaPlayerTrack::Audio, TrackOptions.Audio)
74 Вызывает SetTrack(EMediaPlayerTrack::Subtitle, TrackOptions.Subtitle)
75 Вызывает SetTrack(EMediaPlayerTrack::Text, TrackOptions.Text)
76 Вызывает SetTrack(EMediaPlayerTrack::Caption, TrackOptions.Caption)
77 Вызывает SetTrack(EMediaPlayerTrack::Script, TrackOptions.Script)
78 Вызывает SetTrack(EMediaPlayerTrack::Metadata, TrackOptions.Metadata)
80 Если (InMediaPlayer.IsLooping() != bLooping)
82   Вызывает InMediaPlayer.SetLooping(bLooping)
85 Вызывает InMediaPlayer.SetNativeVolume(FMath::Clamp(Volume, 0.f, 1.f))
87 Если (PlaybackTimeRange.IsSet() && !FMath::IsNearlyZero(PlaybackTimeRange->Size()) && InMediaPlayer.SupportsPlaybackTimeRange())
89   Объявляет — const float DurationSeconds = static_cast<float>(InMediaPlayer.GetDuration().GetTotalSeconds());
91   Если (!FMath::IsNearlyZero(DurationSeconds))
93     Объявляет — const float ClampedMinRange = FMath::Clamp(PlaybackTimeRange->Min, 0.f, FMath::Min(DurationSeconds, PlaybackTimeRange->Max));
94     Объявляет — const float ClampedMaxRange = FMath::Clamp(PlaybackTimeRange->Max, FMath::Min(DurationSeconds, PlaybackTimeRange->Min), DurationSeconds);
96     Если (FMath::IsNearlyEqual(ClampedMinRange, ClampedMaxRange))
98       Вызывает InMediaPlayer.SetPlaybackTimeRange(FFloatInterval(ClampedMinRange, ClampedMaxRange))
103 Записывает в InMediaPlayer.PlayOnOpen значение bPlayOnOpen
105 Если (InMediaPlayer.GetPlayerFacade()->ActivePlayerOptions.IsSet())
107   Объявляет — FMediaPlayerOptions& ActivePlayerOptions = InMediaPlayer.GetPlayerFacade()->ActivePlayerOptions.GetValue();
109   Записывает в ActivePlayerOptions.PlayOnOpen значение bPlayOnOpen ? EMediaPlayerOptionBooleanOverride::Enabled : EMediaPlayerOptionBooleanOverride::Disabled
113   Записывает в ActivePlayerOptions.Loop значение bLooping ? EMediaPlayerOptionBooleanOverride::Enabled : EMediaPlayerOptionBooleanOverride::Disabled
118 Если (!bPlayOnOpen)
120   Вызывает InMediaPlayer.SetRate(0.f)
122 Иначе
122   Если (InMediaPlayer.GetRate() != Rate)
124     Вызывает InMediaPlayer.Seek(0.f)
125     Вызывает InMediaPlayer.Play()
126     Вызывает ApplyRate(InMediaPlayer)
129 Если (InMediaPlayer.GetTimeDelay().GetTotalSeconds() != TimeDelay)
131   Вызывает InMediaPlayer.SetTimeDelay(TimeDelay)
134 Если (InMediaPlayer.Shuffle != bShuffle)
136   Записывает в InMediaPlayer.Shuffle значение bShuffle ? 1 : 0
139 Записывает в InMediaPlayer.CacheAhead значение CacheAhead
140 Записывает в InMediaPlayer.CacheBehind значение CacheBehind
141 Записывает в InMediaPlayer.CacheBehindGame значение CacheBehindGame
```

<a id="sym-257173"></a>

## FMediaStreamPlayerConfig::ApplyConfig::__anonaf59d4930102

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamPlayerConfig.cpp, строка 60 · function

```
FMediaStreamPlayerConfig::ApplyConfig::__anonaf59d4930102(EMediaPlayerTrack InTrack, int32 InTrackIndex)
```

Лямбда AST · строки 60–70

```
59 Захват лямбды — [&InMediaPlayer]
61 Если (const int32 TrackCount = InMediaPlayer.GetNumTracks(InTrack))
63   Объявляет — const int32 ClampedTrackIndex = FMath::Clamp(InTrackIndex, 0, TrackCount - 1);
65   Если (InMediaPlayer.GetSelectedTrack(InTrack) != ClampedTrackIndex)
67     Вызывает InMediaPlayer.SelectTrack(InTrack, ClampedTrackIndex)
```

<a id="sym-257174"></a>

## FMediaStreamPlayerConfig::ApplyRate

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamPlayerConfig.cpp, строка 144 · function

```
bool FMediaStreamPlayerConfig::ApplyRate(UMediaPlayer & InMediaPlayer) const
```

AST · строки 144–188

```
146 Объявляет — bool bFoundRate = false;
147 Объявляет — float NearestRate = 0;
148 Объявляет — TArray<FFloatRange> SupportedRatesList;
149 Вызывает InMediaPlayer.GetSupportedRates(SupportedRatesList, /* Unthinned / no frames drops */ false)
151 Перебор — for (const FFloatRange& SupportedRates : SupportedRatesList)
153   Если (SupportedRates.Contains(Rate))
155     Записывает в NearestRate значение Rate
156     Записывает в bFoundRate значение true
157     Выходит из ближайшего цикла или switch — break;
160   Если (Rate < SupportedRates.GetLowerBoundValue())
162     Объявляет — const float BelowRange = SupportedRates.GetLowerBoundValue() - Rate;
164     Если (!bFoundRate || BelowRange < FMath::Abs(Rate - NearestRate))
166       Записывает в NearestRate значение SupportedRates.GetLowerBoundValue()
167       Записывает в bFoundRate значение true
170   Иначе
170     Если (Rate > SupportedRates.GetUpperBoundValue())
172       Объявляет — const float AboveRange = Rate - SupportedRates.GetUpperBoundValue();
174       Если (!bFoundRate || AboveRange < FMath::Abs(Rate - NearestRate))
176         Записывает в NearestRate значение SupportedRates.GetUpperBoundValue()
177         Записывает в bFoundRate значение true
182 Если (bFoundRate)
184   Возвращает InMediaPlayer.SetRate(NearestRate)
187 Возвращает false
```

<a id="sym-257175"></a>

## FMediaStreamSchemeHandlerCreatePlayerParams::operator <<

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 14 · function

```
FMediaStreamObjectHandlerCreatePlayerParams FMediaStreamSchemeHandlerCreatePlayerParams::operator <<(UObject * InMediaSource) const
```

AST · строки 14–23

```
16 Объявляет — FMediaStreamObjectHandlerCreatePlayerParams NewParams;
17 Записывает в NewParams.MediaStream значение MediaStream
18 Записывает в NewParams.Source значение InMediaSource
19 Записывает в NewParams.CurrentPlayer значение CurrentPlayer
20 Записывает в NewParams.bCanOpenSource значение bCanOpenSource
22 Возвращает NewParams
```

<a id="sym-257176"></a>

## FMediaStreamSchemeHandlerLibrary::GetStreamSourcePtr

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 26 · function

```
FMediaStreamSource * FMediaStreamSchemeHandlerLibrary::GetStreamSourcePtr(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

AST · строки 26–51

```
28 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyHandleWeak.Pin();
30 Если (!PropertyHandle.IsValid())
32   Возвращает nullptr
35 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
37 Если (!Property)
39   Возвращает nullptr
42 Объявляет — TArray<UObject*> Outers;
43 Вызывает PropertyHandle->GetOuterObjects(Outers)
45 Если (Outers.IsEmpty())
47   Возвращает nullptr
50 Возвращает Property->ContainerPtrToValuePtr<FMediaStreamSource>(Outers[0])
```

<a id="sym-257177"></a>

## FMediaStreamSchemeHandlerLibrary::GetScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 53 · function

```
FName FMediaStreamSchemeHandlerLibrary::GetScheme(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

AST · строки 53–64

```
55 Если (TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyHandleWeak.Pin())
57   Если (FMediaStreamSource* StreamSource = GetStreamSourcePtr(PropertyHandle.ToSharedRef()))
59     Возвращает StreamSource->Scheme
63 Возвращает NAME_None
```

<a id="sym-257178"></a>

## FMediaStreamSchemeHandlerLibrary::GetScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 66 · function

```
FName FMediaStreamSchemeHandlerLibrary::GetScheme(UMediaStream * InMediaStream)
```

AST · строки 66–74

```
68 Если (InMediaStream)
70   Возвращает InMediaStream->GetSource().Scheme
73 Возвращает NAME_None
```

<a id="sym-257179"></a>

## FMediaStreamSchemeHandlerLibrary::GetScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 76 · function

```
FName FMediaStreamSchemeHandlerLibrary::GetScheme(TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

AST · строки 76–79

```
78 Возвращает GetScheme(InMediaStreamWeak.Get())
```

<a id="sym-257180"></a>

## FMediaStreamSchemeHandlerLibrary::GetPath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 81 · function

```
FString FMediaStreamSchemeHandlerLibrary::GetPath(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

AST · строки 81–92

```
83 Если (TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyHandleWeak.Pin())
85   Если (FMediaStreamSource* StreamSource = GetStreamSourcePtr(PropertyHandle.ToSharedRef()))
87     Возвращает StreamSource->Path
91 Возвращает FString()
```

<a id="sym-257181"></a>

## FMediaStreamSchemeHandlerLibrary::GetPath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 94 · function

```
FString FMediaStreamSchemeHandlerLibrary::GetPath(UMediaStream * InMediaStream)
```

AST · строки 94–102

```
96 Если (InMediaStream)
98   Возвращает InMediaStream->GetSource().Path
101 Возвращает FString()
```

<a id="sym-257182"></a>

## FMediaStreamSchemeHandlerLibrary::GetPath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 104 · function

```
FString FMediaStreamSchemeHandlerLibrary::GetPath(TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

AST · строки 104–107

```
106 Возвращает GetPath(InMediaStreamWeak.Get())
```

<a id="sym-257183"></a>

## FMediaStreamSchemeHandlerLibrary::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 109 · function

```
void FMediaStreamSchemeHandlerLibrary::SetSource(TSharedRef<IPropertyHandle> InPropertyHandle,const FName & InScheme,const FString & InPath)
```

AST · строки 109–133

```
111 Объявляет — FMediaStreamSource* StreamSource = GetStreamSourcePtr(InPropertyHandle);
113 Если (!StreamSource)
115   Завершает вызов без значения
118 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
119 Объявляет — TArray<UObject*> Outers;
120 Вызывает InPropertyHandle->GetOuterObjects(Outers)
122 Если (Outers.Num() != 1)
124   Завершает вызов без значения
127 Вызывает Outers[0]->PreEditChange(Property)
129 Записывает в *StreamSource значение FMediaStreamSchemeHandlerManager::Get().CreateSource(Outers[0], InScheme, InPath)
131 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::Interactive, Outers);
132 Вызывает Outers[0]->PostEditChangeProperty(Event)
```

<a id="sym-257184"></a>

## FMediaStreamSchemeHandlerLibrary::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 135 · function

```
void FMediaStreamSchemeHandlerLibrary::SetSource(UMediaStream * InMediaStream,const FName & InScheme,const FString & InPath)
```

AST · строки 135–161

```
137 Если (!IsValid(InMediaStream))
139   Завершает вызов без значения
142 Объявляет — FProperty* Property = InMediaStream->GetClass()->FindPropertyByName(UMediaStream::GetSourcePropertyName());
143 Объявляет — UObject* Outer = InMediaStream->GetOuter();
145 Вызывает InMediaStream->PreEditChange(Property)
147 Если (Outer)
149   Вызывает Outer->PreEditChange(Property)
152 Вызывает InMediaStream->SetSource(FMediaStreamSchemeHandlerManager::Get().CreateSource(InMediaStream, InScheme, InPath))
154 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::Interactive, {InMediaStream});
155 Вызывает InMediaStream->PostEditChangeProperty(Event)
157 Если (Outer)
159   Вызывает Outer->PostEditChangeProperty(Event)
```

<a id="sym-257185"></a>

## FMediaStreamSchemeHandlerLibrary::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerLibrary.cpp, строка 163 · function

```
void FMediaStreamSchemeHandlerLibrary::SetSource(TWeakObjectPtr<UMediaStream> InMediaStreamWeak,const FName & InScheme,const FString & InPath)
```

AST · строки 163–166

```
165 Вызывает SetSource(InMediaStreamWeak.Get(), InScheme, InPath)
```

<a id="sym-257186"></a>

## FMediaStreamSchemeHandlerManager::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 11 · function

```
FMediaStreamSchemeHandlerManager & FMediaStreamSchemeHandlerManager::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FMediaStreamSchemeHandlerManager Manager;
14 Возвращает Manager
```

<a id="sym-257187"></a>

## FMediaStreamSchemeHandlerManager::HasSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 17 · function

```
bool FMediaStreamSchemeHandlerManager::HasSchemeHandler(FName InScheme) const
```

Возвращает результат Handlers.Contains с аргументами InScheme. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Handlers.Contains(InScheme)
```

<a id="sym-257188"></a>

## FMediaStreamSchemeHandlerManager::GetSchemeHandlerNames

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 22 · function

```
TArray<FName> FMediaStreamSchemeHandlerManager::GetSchemeHandlerNames() const
```

AST · строки 22–28

```
24 Объявляет — TArray<FName> Keys;
25 Вызывает Handlers.GenerateKeyArray(Keys)
27 Возвращает Keys
```

<a id="sym-257189"></a>

## FMediaStreamSchemeHandlerManager::RegisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 30 · function

```
bool FMediaStreamSchemeHandlerManager::RegisterSchemeHandler(FName InScheme,const TSharedRef<IMediaStreamSchemeHandler> & InHandler)
```

AST · строки 30–40

```
32 Если (Handlers.Contains(InScheme))
34   Возвращает false
37 Вызывает Handlers.Add(InScheme, InHandler)
39 Возвращает true
```

<a id="sym-257190"></a>

## FMediaStreamSchemeHandlerManager::UnregisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 42 · function

```
TSharedPtr<IMediaStreamSchemeHandler> FMediaStreamSchemeHandlerManager::UnregisterSchemeHandler(FName InScheme)
```

AST · строки 42–53

```
44 Если (const TSharedRef<IMediaStreamSchemeHandler>* HandlerPtr = Handlers.Find(InScheme))
46   Объявляет — TSharedRef<IMediaStreamSchemeHandler> Handler = *HandlerPtr;
47   Вызывает Handlers.Remove(InScheme)
49   Возвращает Handler
52 Возвращает nullptr
```

<a id="sym-257191"></a>

## FMediaStreamSchemeHandlerManager::GetHandlerTypeForScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 55 · function

```
TSharedPtr<IMediaStreamSchemeHandler> FMediaStreamSchemeHandlerManager::GetHandlerTypeForScheme(FName InScheme) const
```

AST · строки 55–69

```
57 Если (InScheme.IsNone())
59   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Scheme in FMediaStreamSchemeHandlerManager::GetHandlerTypeForScheme")
60   Возвращает nullptr
63 Если (const TSharedRef<IMediaStreamSchemeHandler>* HandlerPtr = Handlers.Find(InScheme))
65   Возвращает *HandlerPtr
68 Возвращает nullptr
```

<a id="sym-257192"></a>

## FMediaStreamSchemeHandlerManager::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 71 · function

```
UMediaPlayer * FMediaStreamSchemeHandlerManager::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams) const
```

AST · строки 71–83

```
73 Объявляет — const FMediaStreamSource& Source = InParams.MediaStream->GetSource();
74 Объявляет — const TSharedRef<IMediaStreamSchemeHandler>* HandlerPtr = Handlers.Find(Source.Scheme);
76 Если (!HandlerPtr)
78   Вызывает UE_LOGF(LogMediaStream, Error, "No handler for scheme in FMediaStreamSchemeHandlerManager::CreateOrUpdatePlayer [%ls]", *Source.Scheme.ToString())
79   Возвращает nullptr
82 Возвращает (*HandlerPtr)->CreateOrUpdatePlayer(InParams)
```

<a id="sym-257193"></a>

## FMediaStreamSchemeHandlerManager::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerManager.cpp, строка 85 · function

```
FMediaStreamSource FMediaStreamSchemeHandlerManager::CreateSource(UObject * InOuter,FName InScheme,const FString & InPath) const
```

AST · строки 85–102

```
87 Если (!IsValid(InOuter))
89   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamSchemeHandlerManager::GetSourceFromSchemePath")
90   Возвращает {}
93 Объявляет — const TSharedRef<IMediaStreamSchemeHandler>* HandlerPtr = Handlers.Find(InScheme);
95 Если (!HandlerPtr)
97   Вызывает UE_LOGF(LogMediaStream, Error, "Missing handler for Scheme in FMediaStreamSchemeHandlerManager::GetMediaSourceFromSchemePath [%ls://%ls]", *InScheme.ToString(), *InPath)
98   Возвращает {}
101 Возвращает (*HandlerPtr)->CreateSource(InOuter, InPath)
```

<a id="sym-257194"></a>

## UMediaStreamSchemeHandlerSubsystem::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerSubsystem.cpp, строка 12 · function

```
UMediaStreamSchemeHandlerSubsystem * UMediaStreamSchemeHandlerSubsystem::Get()
```

AST · строки 12–35

```
14 Если (!UObjectInitialized())
16   Вызывает UE_LOGF(LogMediaStream, Error, "UObject system not initialized in UMediaStreamSchemeHandlerSubsystem::Get")
17   Возвращает nullptr
20 Если (!GEngine)
22   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid GEngine in UMediaStreamSchemeHandlerSubsystem::Get")
23   Возвращает nullptr
26 Объявляет — UMediaStreamSchemeHandlerSubsystem* SchemeHandlerSubsystem = GEngine->GetEngineSubsystem<UMediaStreamSchemeHandlerSubsystem>();
28 Если (!SchemeHandlerSubsystem)
30   Вызывает UE_LOGF(LogMediaStream, Error, "Unable to find Media Source Url Handler Subsystem in UMediaStreamSchemeHandlerSubsystem::Get")
31   Возвращает nullptr
34 Возвращает SchemeHandlerSubsystem
```

<a id="sym-257195"></a>

## UMediaStreamSchemeHandlerSubsystem::HasSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerSubsystem.cpp, строка 37 · function

```
bool UMediaStreamSchemeHandlerSubsystem::HasSchemeHandler(FName InScheme) const
```

AST · строки 37–40

```
39 Возвращает FMediaStreamSchemeHandlerManager::Get().HasSchemeHandler(InScheme)
```

<a id="sym-257196"></a>

## UMediaStreamSchemeHandlerSubsystem::GetSchemeHandlerNames

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerSubsystem.cpp, строка 42 · function

```
TArray<FName> UMediaStreamSchemeHandlerSubsystem::GetSchemeHandlerNames() const
```

AST · строки 42–45

```
44 Возвращает FMediaStreamSchemeHandlerManager::Get().GetSchemeHandlerNames()
```

<a id="sym-257197"></a>

## UMediaStreamSchemeHandlerSubsystem::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerSubsystem.cpp, строка 47 · function

```
UMediaPlayer * UMediaStreamSchemeHandlerSubsystem::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams) const
```

AST · строки 47–50

```
49 Возвращает FMediaStreamSchemeHandlerManager::Get().CreateOrUpdatePlayer(InParams)
```

<a id="sym-257198"></a>

## UMediaStreamSchemeHandlerSubsystem::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSchemeHandlerSubsystem.cpp, строка 52 · function

```
FMediaStreamSource UMediaStreamSchemeHandlerSubsystem::CreateSource(UObject * InOuter,FName InScheme,const FString & InPath) const
```

AST · строки 52–55

```
54 Возвращает FMediaStreamSchemeHandlerManager::Get().CreateSource(InOuter, InScheme, InPath)
```

<a id="sym-257199"></a>

## FMediaStreamSource::operator ==

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSource.cpp, строка 9 · function

```
bool FMediaStreamSource::operator ==(const FMediaStreamSource & InOther) const
```

AST · строки 9–13

```
11 Возвращает Scheme == InOther.Scheme && (Scheme.IsNone() || (Path.Equals(InOther.Path)))
```

<a id="sym-257200"></a>

## UMediaStreamSourceBlueprintFunctionLibrary::GetSchemeTypes

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSource.cpp, строка 15 · function

```
TArray<FName> UMediaStreamSourceBlueprintFunctionLibrary::GetSchemeTypes()
```

AST · строки 15–18

```
17 Возвращает FMediaStreamSchemeHandlerManager::Get().GetSchemeHandlerNames()
```

<a id="sym-257201"></a>

## UMediaStreamSourceBlueprintLibrary::IsValidMediaSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 16 · function

```
bool UMediaStreamSourceBlueprintLibrary::IsValidMediaSource(const FMediaStreamSource & InSource)
```

AST · строки 16–19

```
18 Возвращает !InSource.Scheme.IsNone() && !InSource.Path.IsEmpty()
```

<a id="sym-257202"></a>

## UMediaStreamSourceBlueprintLibrary::IsAssetValid

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 21 · function

```
bool UMediaStreamSourceBlueprintLibrary::IsAssetValid(const TSoftObjectPtr<UObject> & InAsset)
```

AST · строки 21–24

```
23 Возвращает IsAssetSoftPathValid(InAsset.ToSoftObjectPath())
```

<a id="sym-257203"></a>

## UMediaStreamSourceBlueprintLibrary::IsAssetPathValid

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 26 · function

```
bool UMediaStreamSourceBlueprintLibrary::IsAssetPathValid(const FString & InPath)
```

AST · строки 26–29

```
28 Возвращает IsAssetSoftPathValid(FSoftObjectPath(InPath))
```

<a id="sym-257204"></a>

## UMediaStreamSourceBlueprintLibrary::IsAssetSoftPathValid

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 31 · function

```
bool UMediaStreamSourceBlueprintLibrary::IsAssetSoftPathValid(const FSoftObjectPath & InPath)
```

AST · строки 31–34

```
33 Возвращает !InPath.IsNull() && InPath.IsValid() && InPath.IsAsset()
```

<a id="sym-257205"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 36 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath(UMediaStream * InMediaStream,FName InScheme,const FString & InPath)
```

AST · строки 36–57

```
38 Если (!IsValid(InMediaStream))
40   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath")
41   Возвращает {}
44 Если (InScheme.IsNone())
46   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Scheme in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath")
47   Возвращает {}
50 Если (InPath.IsEmpty())
52   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Path in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath")
53   Возвращает {}
56 Возвращает FMediaStreamSchemeHandlerManager::Get().CreateSource(InMediaStream, InScheme, InPath)
```

<a id="sym-257206"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 59 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset(UMediaStream * InMediaStream,const TSoftObjectPtr<UObject> & InObject)
```

AST · строки 59–74

```
61 Если (!IsValid(InMediaStream))
63   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset")
64   Возвращает {}
67 Если (InObject.IsNull())
69   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Asset in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset")
70   Возвращает {}
73 Возвращает MakeMediaSourceFromSchemePath(InMediaStream, FMediaStreamAssetSchemeHandler::Scheme, InObject.ToSoftObjectPath().ToString())
```

<a id="sym-257207"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromStreamName

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 76 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromStreamName(UMediaStream * InMediaStream,FName InStreamName)
```

AST · строки 76–91

```
78 Если (!IsValid(InMediaStream))
80   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromStreamName")
81   Возвращает {}
84 Если (InStreamName.IsNone())
86   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Stream Name in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromStreamName")
87   Возвращает {}
90 Возвращает MakeMediaSourceFromSchemePath(InMediaStream, FMediaStreamManagedSchemeHandler::Scheme, InStreamName.GetPlainNameString())
```

<a id="sym-257208"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromFile

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 93 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromFile(UMediaStream * InMediaStream,const FString & InFileName)
```

AST · строки 93–108

```
95 Если (!IsValid(InMediaStream))
97   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromFile")
98   Возвращает {}
101 Если (InFileName.IsEmpty())
103   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid File Name in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromFile")
104   Возвращает {}
107 Возвращает MakeMediaSourceFromSchemePath(InMediaStream, FMediaStreamFileSchemeHandler::Scheme, InFileName)
```

<a id="sym-257209"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobject

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 110 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobject(UMediaStream * InMediaStream,UObject * InObject)
```

AST · строки 110–148

```
112 Если (!IsValid(InMediaStream))
114   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromObject")
115   Возвращает {}
118 Если (!IsValid(InObject))
120   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Object in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromObject")
121   Возвращает {}
124 Если (InObject->IsAsset())
126   Вызывает UE_LOGF(LogMediaStream, Error, "Asset given instead of Subobject in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromObject [%ls]", *InObject->GetPathName())
127   Возвращает {}
130 Объявляет — const UClass* ObjectClass = InObject->GetClass();
132 Если (!FMediaStreamObjectHandlerManager::Get().CanHandleObject(ObjectClass))
134   Вызывает UE_LOGF(LogMediaStream, Error, "No registered handler for class in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromObject [%ls]", *ObjectClass->GetName())
135   Возвращает {}
138 Объявляет — const FString FullPath = InObject->GetPathName();
139 Объявляет — const FString RelativePath = InObject->GetPathName(InMediaStream);
141 Если (FullPath == RelativePath)
143   Вызывает UE_LOGF(LogMediaStream, Error, "Subobject is not a descendant of the Root Object in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromObject")
144   Возвращает {}
147 Возвращает MakeMediaSourceFromSchemePath(InMediaStream, FMediaStreamSubobjectSchemeHandler::Scheme, InObject->GetName())
```

<a id="sym-257210"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobjectClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamSourceBlueprintLibrary.cpp, строка 150 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobjectClass(UMediaStream * InMediaStream,const UClass * InClass)
```

AST · строки 150–173

```
152 Если (!IsValid(InMediaStream))
154   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromClass")
155   Возвращает {}
158 Если (!IsValid(InClass))
160   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Class in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromClass")
161   Возвращает {}
164 Если (!FMediaStreamObjectHandlerManager::Get().CanHandleObject(InClass))
166   Вызывает UE_LOGF(LogMediaStream, Error, "No registered handler for class in UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromClass [%ls]", *InClass->GetName())
167   Возвращает {}
170 Объявляет — UObject* Object = NewObject<UObject>(InMediaStream, InClass, NAME_None, RF_Transactional);
172 Возвращает MakeMediaSourceFromSubobject(InMediaStream, Object)
```

<a id="sym-257211"></a>

## FMediaStreamTextureConfig::operator ==

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamTextureConfig.cpp, строка 7 · function

```
bool FMediaStreamTextureConfig::operator ==(const FMediaStreamTextureConfig & InOther) const
```

Результат определяет оператор == для левого операнда bEnableMipGen и правого операнда InOther.bEnableMipGen.

AST · строки 7–10

```
9 Возвращает bEnableMipGen == InOther.bEnableMipGen
```

<a id="sym-257212"></a>

## FMediaStreamTextureConfig::ApplyConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamTextureConfig.cpp, строка 12 · function

```
void FMediaStreamTextureConfig::ApplyConfig(UMediaTexture & InMediaTexture) const
```

AST · строки 12–21

```
14 Если (InMediaTexture.EnableGenMips == bEnableMipGen)
16   Завершает вызов без значения
19 Записывает в InMediaTexture.EnableGenMips значение bEnableMipGen
20 Вызывает InMediaTexture.UpdateResource()
```

<a id="sym-257213"></a>

## UE::MediaStream::Utils::MakePlayerOptions

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamUtils.cpp, строка 12 · function

```
FMediaPlayerOptions UE::MediaStream::Utils::MakePlayerOptions(const UMediaStream * InMediaStream)
```

AST · строки 12–31

```
14 Если (InMediaStream)
16   Если (const IMediaStreamPlayer* MediaStreamPlayer = InMediaStream->GetPlayer().GetInterface())
19     Объявляет — TMap<FName, FVariant> ExtraOptions;
20     Если (UMediaTexture* ViewTexture = MediaStreamPlayer->GetMediaTexture())
22       Вызывает ExtraOptions.Emplace(MediaPlayerOptionValues::ViewMediaTexture(), FVariant(FSoftObjectPath(ViewTexture).ToString()))
24     Возвращает MediaStreamPlayer->GetPlayerConfig().CreateOptions(MediaStreamPlayer->GetRequestedSeekTime(), ExtraOptions)
28 Объявляет — FMediaPlayerOptions Options;
29 Вызывает Options.SetAllAsOptional()
30 Возвращает Options
```

<a id="sym-257214"></a>

## UE::MediaStream::Utils::BindMediaTextureToPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamUtils.cpp, строка 33 · function

```
void UE::MediaStream::Utils::BindMediaTextureToPlayer(const UMediaStream * InMediaStream,UMediaPlayer * InMediaPlayer)
```

AST · строки 33–52

```
39 Вызывает ensureMsgf(InMediaPlayer != nullptr, TEXT("UE::MediaStream::Utils::BindMediaTextureToPlayer called with a null player; the texture's existing player will be detached."))
42 Если (InMediaStream)
44   Если (const IMediaStreamPlayer* MediaStreamPlayer = InMediaStream->GetPlayer().GetInterface())
46     Если (UMediaTexture* MediaTexture = MediaStreamPlayer->GetMediaTexture())
48       Вызывает MediaTexture->SetMediaPlayer(InMediaPlayer)
```

<a id="sym-257215"></a>

## UE::MediaStream::Utils::MakePlayerOptions

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamUtils.h, строка 13 · prototype

```
FMediaPlayerOptions UE::MediaStream::Utils::MakePlayerOptions(const UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257213)

Комментарий исходника

```
Build player options from the stream's config; injects a ViewMediaTexture entry pointing at the stream's media texture when available.
```

<a id="sym-257216"></a>

## UE::MediaStream::Utils::BindMediaTextureToPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/MediaStreamUtils.h, строка 20 · prototype

```
void UE::MediaStream::Utils::BindMediaTextureToPlayer(const UMediaStream * InMediaStream,UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0258.md#sym-257214)

Комментарий исходника

```
Assign the media player to the current media stream's media texture.
@param InMediaStream Media stream to get the media texture from.
@param InMediaPlayer Media player to bind to the media texture.
```

<a id="sym-257217"></a>

## FMediaStreamMediaPlaylistHandler::GetClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaPlaylistHandler.cpp, строка 11 · function

```
UClass * FMediaStreamMediaPlaylistHandler::GetClass()
```

Возвращает результат UMediaPlaylist::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает UMediaPlaylist::StaticClass()
```

<a id="sym-257218"></a>

## FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaPlaylistHandler.cpp, строка 16 · function

```
UMediaPlayer * FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

AST · строки 16–81

```
18 Если (!InParams.MediaStream)
20   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer")
21   Возвращает nullptr
24 Если (!InParams.Source)
26   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Source Object in FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer")
27   Возвращает nullptr
30 Объявляет — UMediaPlaylist* MediaPlaylist = Cast<UMediaPlaylist>(InParams.Source);
32 Если (!MediaPlaylist)
34   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Playlist in FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer")
35   Возвращает nullptr
38 Если (InParams.CurrentPlayer)
40   Объявляет — UMediaSource* FirstPlaylistEntry = MediaPlaylist->Get(0);
42   Если (InParams.bCanOpenSource)
46     Вызывает UE::MediaStream::Utils::BindMediaTextureToPlayer(InParams.MediaStream, InParams.CurrentPlayer)
49   Объявляет — const bool bIsValidPlayer = InParams.bCanOpenSource ? InParams.CurrentPlayer->OpenPlaylist(MediaPlaylist) : (!FirstPlaylistEntry || InParams.CurrentPlayer->CanPlaySource(FirstPlaylistEntry));
53   Если (bIsValidPlayer)
55     Возвращает InParams.CurrentPlayer
59 Если (!InParams.bCanOpenSource)
61   Вызывает UE_LOGF(LogMediaStream, Error, "Cannot create new player at the moment in FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer")
62   Возвращает nullptr
65 Объявляет — UMediaPlayer* MediaPlayer = NewObject<UMediaPlayer>(InParams.MediaStream);
67 Если (!IsRunningCommandlet())
71   Вызывает UE::MediaStream::Utils::BindMediaTextureToPlayer(InParams.MediaStream, MediaPlayer)
73   Если (!MediaPlayer->OpenPlaylist(MediaPlaylist))
75     Вызывает UE_LOGF(LogMediaStream, Error, "Unable to create player for Media Playlist in FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer")
76     Возвращает nullptr
80 Возвращает MediaPlayer
```

<a id="sym-257219"></a>

## FMediaStreamMediaPlaylistHandler::GetClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaPlaylistHandler.h, строка 10 · prototype

```
UClass * FMediaStreamMediaPlaylistHandler::GetClass()
```

[Разбор связанной реализации](symbols-0258.md#sym-257217)

<a id="sym-257220"></a>

## FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaPlaylistHandler.h, строка 13 · prototype

```
UMediaPlayer * FMediaStreamMediaPlaylistHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257218)

Комментарий исходника

```
~ Begin IMediaStreamObjectHandler
```

<a id="sym-257221"></a>

## FMediaStreamMediaSourceHandler::GetClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaSourceHandler.cpp, строка 12 · function

```
UClass * FMediaStreamMediaSourceHandler::GetClass()
```

Возвращает результат UMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UMediaSource::StaticClass()
```

<a id="sym-257222"></a>

## FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaSourceHandler.cpp, строка 17 · function

```
UMediaPlayer * FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

AST · строки 17–86

```
19 Если (!InParams.MediaStream)
21   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer")
22   Возвращает nullptr
25 Если (!InParams.Source)
27   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Source Object in FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer")
28   Возвращает nullptr
31 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = InParams.MediaStream->GetPlayer().GetInterface();
33 Если (!MediaStreamPlayer)
35   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream Player in FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer")
36   Возвращает nullptr
39 Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(InParams.Source);
41 Если (!MediaSource)
43   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Source in FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer")
44   Возвращает nullptr
47 Если (InParams.CurrentPlayer)
49   Если (InParams.bCanOpenSource)
52     Вызывает UE::MediaStream::Utils::BindMediaTextureToPlayer(InParams.MediaStream, InParams.CurrentPlayer)
55   Объявляет — const bool bIsValidPlayer = InParams.bCanOpenSource ? InParams.CurrentPlayer->OpenSourceWithOptions(MediaSource, UE::MediaStream::Utils::MakePlayerOptions(InParams.MediaStream)) : InParams.CurrentPlayer->CanPlaySource(MediaSource);
59   Если (bIsValidPlayer)
61     Возвращает InParams.CurrentPlayer
65 Если (!InParams.bCanOpenSource)
67   Вызывает UE_LOGF(LogMediaStream, Error, "Cannot create new player at the moment in FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer")
68   Возвращает nullptr
71 Объявляет — UMediaPlayer* MediaPlayer = NewObject<UMediaPlayer>(InParams.MediaStream, NAME_None, RF_Transactional);
73 Если (!IsRunningCommandlet())
76   Вызывает UE::MediaStream::Utils::BindMediaTextureToPlayer(InParams.MediaStream, MediaPlayer)
78   Если (!MediaPlayer->OpenSourceWithOptions(MediaSource, UE::MediaStream::Utils::MakePlayerOptions(InParams.MediaStream)))
80     Вызывает UE_LOGF(LogMediaStream, Error, "Unable to create player for Media Source in FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer")
81     Возвращает nullptr
85 Возвращает MediaPlayer
```

<a id="sym-257223"></a>

## FMediaStreamMediaSourceHandler::GetClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaSourceHandler.h, строка 10 · prototype

```
UClass * FMediaStreamMediaSourceHandler::GetClass()
```

[Разбор связанной реализации](symbols-0258.md#sym-257221)

<a id="sym-257224"></a>

## FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaSourceHandler.h, строка 13 · prototype

```
UMediaPlayer * FMediaStreamMediaSourceHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257222)

Комментарий исходника

```
~ Begin IMediaStreamObjectHandler
```

<a id="sym-257225"></a>

## FMediaStreamMediaStreamHandler::GetClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaStreamHandler.cpp, строка 10 · function

```
UClass * FMediaStreamMediaStreamHandler::GetClass()
```

Возвращает результат UMediaStream::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UMediaStream::StaticClass()
```

<a id="sym-257226"></a>

## FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaStreamHandler.cpp, строка 15 · function

```
UMediaPlayer * FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

AST · строки 15–54

```
17 Если (!InParams.MediaStream)
19   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer")
20   Возвращает nullptr
23 Если (!InParams.Source)
25   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Source Object in FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer")
26   Возвращает nullptr
29 Объявляет — UMediaStream* MediaStream = Cast<UMediaStream>(InParams.Source);
31 Если (!MediaStream)
33   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer")
34   Возвращает nullptr
37 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface();
39 Если (!MediaStreamPlayer)
41   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream Player in FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer")
42   Возвращает nullptr
45 Объявляет — UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer();
47 Если (!MediaPlayer)
49   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Player FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer")
50   Возвращает nullptr
53 Возвращает MediaPlayer
```

<a id="sym-257227"></a>

## FMediaStreamMediaStreamHandler::GetClass

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaStreamHandler.h, строка 10 · prototype

```
UClass * FMediaStreamMediaStreamHandler::GetClass()
```

[Разбор связанной реализации](symbols-0258.md#sym-257225)

<a id="sym-257228"></a>

## FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/ObjectHandlers/MediaStreamMediaStreamHandler.h, строка 13 · prototype

```
UMediaPlayer * FMediaStreamMediaStreamHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257226)

Комментарий исходника

```
~ Begin IMediaStreamObjectHandler
```

<a id="sym-257229"></a>

## FMediaStreamLocalPlayerClockSink::FMediaStreamLocalPlayerClockSink

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 30 · function

```
FMediaStreamLocalPlayerClockSink::FMediaStreamLocalPlayerClockSink(UMediaStreamLocalPlayer & InPlayer)
```

AST · строки 30–32

```
31 Инициализирует — : PlayerWeak(&InPlayer)
32 Пустое тело функции.
```

<a id="sym-257230"></a>

## FMediaStreamLocalPlayerClockSink::~FMediaStreamLocalPlayerClockSink

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 34 · prototype

```
FMediaStreamLocalPlayerClockSink::~FMediaStreamLocalPlayerClockSink()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257231"></a>

## FMediaStreamLocalPlayerClockSink::GetMediaClock

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 37 · function

```
IMediaClock * FMediaStreamLocalPlayerClockSink::GetMediaClock()
```

AST · строки 37–44

```
39 Если (IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media"))
41   Возвращает &MediaModule->GetClock()
43 Возвращает nullptr
```

<a id="sym-257232"></a>

## FMediaStreamLocalPlayerClockSink::RegisterClockSink

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 47 · function

```
void FMediaStreamLocalPlayerClockSink::RegisterClockSink(UMediaStreamLocalPlayer & InPlayer)
```

AST · строки 47–57

```
49 Если (!InPlayer.ClockSink.IsValid())
51   Если (IMediaClock* MediaClock = GetMediaClock())
53     Записывает в InPlayer.ClockSink значение MakeShared<FMediaStreamLocalPlayerClockSink>(InPlayer)
54     Вызывает MediaClock->AddSink(InPlayer.ClockSink.ToSharedRef())
```

<a id="sym-257233"></a>

## FMediaStreamLocalPlayerClockSink::UnregisterClockSink

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 60 · function

```
void FMediaStreamLocalPlayerClockSink::UnregisterClockSink(UMediaStreamLocalPlayer & InPlayer)
```

AST · строки 60–70

```
62 Если (InPlayer.ClockSink.IsValid())
64   Если (IMediaClock* MediaClock = GetMediaClock())
66     Вызывает MediaClock->RemoveSink(InPlayer.ClockSink.ToSharedRef())
68   Вызывает InPlayer.ClockSink.Reset()
```

<a id="sym-257234"></a>

## FMediaStreamLocalPlayerClockSink::TickOutput

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 73 · function

```
void FMediaStreamLocalPlayerClockSink::TickOutput(FTimespan InDeltaTime,FTimespan InTimecode)
```

AST · строки 73–82

```
75 Если (UMediaStreamLocalPlayer* Player = PlayerWeak.Get())
77   Вызывает Player->Initialize()
80   Вызывает UnregisterClockSink(*Player)
```

<a id="sym-257235"></a>

## UMediaStreamLocalPlayer::~UMediaStreamLocalPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 89 · function

```
UMediaStreamLocalPlayer::~UMediaStreamLocalPlayer()
```

AST · строки 89–97

```
91 Если (!UObjectInitialized())
93   Завершает вызов без значения
96 Вызывает DeinitPlayer()
```

<a id="sym-257236"></a>

## UMediaStreamLocalPlayer::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 99 · function

```
UMediaStream * UMediaStreamLocalPlayer::GetMediaStream() const
```

AST · строки 99–107

```
101 Если (UObjectInitialized())
103   Возвращает Cast<UMediaStream>(GetOuter())
106 Возвращает nullptr
```

<a id="sym-257237"></a>

## UMediaStreamLocalPlayer::IsReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 109 · function

```
bool UMediaStreamLocalPlayer::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-257238"></a>

## UMediaStreamLocalPlayer::OnCreated

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 114 · function

```
void UMediaStreamLocalPlayer::OnCreated()
```

AST · строки 114–118

```
116 Записывает в MediaTexture значение NewObject<UMediaTexture>(this)
117 Вызывает InitTexture()
```

<a id="sym-257239"></a>

## UMediaStreamLocalPlayer::Deinitialize

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 120 · function

```
void UMediaStreamLocalPlayer::Deinitialize()
```

AST · строки 120–124

```
122 Вызывает DeinitPlayer()
123 Вызывает DeinitTexture()
```

<a id="sym-257240"></a>

## UMediaStreamLocalPlayer::PreEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 127 · function

```
void UMediaStreamLocalPlayer::PreEditUndo()
```

AST · строки 127–133

```
129 Вызывает Super::PreEditUndo()
131 Записывает в TextureConfig_PreUndo значение TextureConfig
132 Записывает в PlayerConfig_PreUndo значение PlayerConfig
```

<a id="sym-257241"></a>

## UMediaStreamLocalPlayer::PostEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 135 · function

```
void UMediaStreamLocalPlayer::PostEditUndo()
```

AST · строки 135–148

```
137 Вызывает Super::PostEditUndo()
139 Если (TextureConfig_PreUndo != TextureConfig)
141   Вызывает ApplyTextureConfig()
144 Если (PlayerConfig_PreUndo != PlayerConfig)
146   Вызывает ApplyPlayerConfig()
```

<a id="sym-257242"></a>

## UMediaStreamLocalPlayer::PostEditChangeProperty

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 150 · function

```
void UMediaStreamLocalPlayer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 150–187

```
152 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
154 Объявляет — static const FName PlayerConfigName = GET_MEMBER_NAME_CHECKED(UMediaStreamLocalPlayer, PlayerConfig);
155 Объявляет — static const FName TextureConfigName = GET_MEMBER_NAME_CHECKED(UMediaStreamLocalPlayer, TextureConfig);
156 Объявляет — static const FName RequestedSeekTimeName = GET_MEMBER_NAME_CHECKED(UMediaStreamLocalPlayer, RequestedSeekFrame);
157 Объявляет — static const FName PlaybackStateName = GET_MEMBER_NAME_CHECKED(UMediaStreamLocalPlayer, PlaybackState);
158 Объявляет — static const FName PlaylistIndexName = GET_MEMBER_NAME_CHECKED(UMediaStreamLocalPlayer, PlaylistIndex);
160 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
162 Если (PropertyName == PlayerConfigName)
164   Вызывает ApplyPlayerConfig()
166 Иначе
166   Если (PropertyName == TextureConfigName)
168     Вызывает ApplyTextureConfig()
170   Иначе
170     Если (PropertyName == RequestedSeekTimeName)
172       Вызывает ApplyRequestedSeekFrame()
174     Иначе
174       Если (PropertyName == PlaybackStateName)
176         Вызывает ApplyPlaybackState()
178       Иначе
178         Если (PropertyName == PlaylistIndexName)
180           Вызывает ApplyPlaylistIndex()
183 Если (UMediaStream* MediaStream = GetMediaStream())
185   Вызывает MediaStream->GetOnPlayerChanged().Broadcast(MediaStream)
```

<a id="sym-257243"></a>

## UMediaStreamLocalPlayer::PostDuplicate

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 190 · function

```
void UMediaStreamLocalPlayer::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 190–200

```
192 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
194 Ветка препроцессора — #if WITH_EDITOR
195   Записывает в bIsPIE значение bInDuplicateForPIE
199 Вызывает FMediaStreamLocalPlayerClockSink::RegisterClockSink(*this)
```

<a id="sym-257244"></a>

## UMediaStreamLocalPlayer::PostEditImport

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 202 · function

```
void UMediaStreamLocalPlayer::PostEditImport()
```

AST · строки 202–208

```
204 Вызывает Super::PostEditImport()
207 Вызывает FMediaStreamLocalPlayerClockSink::RegisterClockSink(*this)
```

<a id="sym-257245"></a>

## UMediaStreamLocalPlayer::PostLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 210 · function

```
void UMediaStreamLocalPlayer::PostLoad()
```

AST · строки 210–218

```
212 Вызывает Super::PostLoad()
214 Записывает в bAllowOpenSource значение FMediaStreamModule::Get().CanOpenSourceOnLoad()
217 Вызывает FMediaStreamLocalPlayerClockSink::RegisterClockSink(*this)
```

<a id="sym-257246"></a>

## UMediaStreamLocalPlayer::PostNetReceive

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 220 · function

```
void UMediaStreamLocalPlayer::PostNetReceive()
```

AST · строки 220–226

```
222 Вызывает Super::PostNetReceive()
225 Вызывает FMediaStreamLocalPlayerClockSink::RegisterClockSink(*this)
```

<a id="sym-257247"></a>

## UMediaStreamLocalPlayer::BeginDestroy

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 228 · function

```
void UMediaStreamLocalPlayer::BeginDestroy()
```

AST · строки 228–233

```
230 Вызывает Super::BeginDestroy()
232 Вызывает Deinitialize()
```

<a id="sym-257248"></a>

## UMediaStreamLocalPlayer::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 235 · function

```
void UMediaStreamLocalPlayer::OnSourceChanged(const FMediaStreamSource & InSource)
```

AST · строки 235–240

```
237 Записывает в bPlayerNeedsUpdate значение true
239 Вызывает Initialize()
```

<a id="sym-257249"></a>

## UMediaStreamLocalPlayer::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 242 · function

```
UMediaTexture * UMediaStreamLocalPlayer::GetMediaTexture() const
```

AST · строки 242–245

```
244 Возвращает MediaTexture
```

<a id="sym-257250"></a>

## UMediaStreamLocalPlayer::GetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 247 · function

```
const FMediaStreamTextureConfig & UMediaStreamLocalPlayer::GetTextureConfig() const
```

Границы Ctags · строки 247–250

```
249 Возвращает TextureConfig
```

<a id="sym-257251"></a>

## UMediaStreamLocalPlayer::SetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 252 · function

```
void UMediaStreamLocalPlayer::SetTextureConfig(const FMediaStreamTextureConfig & InTextureConfig)
```

AST · строки 252–257

```
254 Записывает в TextureConfig значение InTextureConfig
256 Вызывает ApplyTextureConfig()
```

<a id="sym-257252"></a>

## UMediaStreamLocalPlayer::ApplyTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 259 · function

```
void UMediaStreamLocalPlayer::ApplyTextureConfig()
```

AST · строки 259–265

```
261 Если (IsValid(MediaTexture))
263   Вызывает TextureConfig.ApplyConfig(*MediaTexture)
```

<a id="sym-257253"></a>

## UMediaStreamLocalPlayer::SetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 267 · function

```
bool UMediaStreamLocalPlayer::SetPlaylistIndex(int32 InIndex)
```

AST · строки 267–272

```
269 Записывает в PlaylistIndex значение InIndex
271 Возвращает ApplyPlaylistIndex()
```

<a id="sym-257254"></a>

## UMediaStreamLocalPlayer::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 274 · function

```
UMediaPlayer * UMediaStreamLocalPlayer::GetPlayer() const
```

AST · строки 274–282

```
276 Если (IsValid(Player.Get()))
278   Возвращает Player
281 Возвращает nullptr
```

<a id="sym-257255"></a>

## UMediaStreamLocalPlayer::HasValidPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 284 · function

```
bool UMediaStreamLocalPlayer::HasValidPlayer() const
```

AST · строки 284–287

```
286 Возвращает IsValid(Player.Get())
```

<a id="sym-257256"></a>

## UMediaStreamLocalPlayer::GetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 289 · function

```
const FMediaStreamPlayerConfig & UMediaStreamLocalPlayer::GetPlayerConfig() const
```

Границы Ctags · строки 289–292

```
291 Возвращает PlayerConfig
```

<a id="sym-257257"></a>

## UMediaStreamLocalPlayer::SetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 294 · function

```
void UMediaStreamLocalPlayer::SetPlayerConfig(const FMediaStreamPlayerConfig & InPlayerConfig)
```

AST · строки 294–299

```
296 Записывает в PlayerConfig значение InPlayerConfig
298 Вызывает ApplyPlayerConfig()
```

<a id="sym-257258"></a>

## UMediaStreamLocalPlayer::ApplyPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 301 · function

```
void UMediaStreamLocalPlayer::ApplyPlayerConfig()
```

AST · строки 301–334

```
303 Если (!IsValid(Player))
305   Завершает вызов без значения
309 Ветка препроцессора — #if WITH_EDITOR
310   Объявляет — const bool bOverridePlayOnOpen = HasAnyFlags(RF_WasLoaded) && !bIsPIE && !FMediaStreamModule::Get().CanAutoplay();
311   Ветка препроцессора — #else
312     Объявляет — const bool bOverridePlayOnOpen = HasAnyFlags(RF_WasLoaded) && !FMediaStreamModule::Get().CanAutoplay();
315 Если (!bOverridePlayOnOpen)
317   Вызывает PlayerConfig.ApplyConfig(*Player)
318   Завершает вызов без значения
321 Объявляет — const bool bInitialPlayOnOpen = PlayerConfig.bPlayOnOpen;
323 Если (bOverridePlayOnOpen)
325   Записывает в PlayerConfig.bPlayOnOpen значение false
328 Вызывает PlayerConfig.ApplyConfig(*Player)
330 Если (bOverridePlayOnOpen)
332   Записывает в PlayerConfig.bPlayOnOpen значение bInitialPlayOnOpen
```

<a id="sym-257259"></a>

## UMediaStreamLocalPlayer::GetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 336 · function

```
float UMediaStreamLocalPlayer::GetRequestedSeekTime() const
```

AST · строки 336–351

```
338 Если (!IsValid(Player))
340   Возвращает 0.f
343 Объявляет — float FrameRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
345 Если (FMath::IsNearlyZero(FrameRate))
347   Возвращает 0.f
350 Возвращает static_cast<float>(RequestedSeekFrame) / FrameRate
```

<a id="sym-257260"></a>

## UMediaStreamLocalPlayer::SetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 353 · function

```
bool UMediaStreamLocalPlayer::SetRequestedSeekTime(float InTime)
```

AST · строки 353–370

```
355 Если (!IsValid(Player))
357   Возвращает false
360 Объявляет — float FrameRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
362 Если (FMath::IsNearlyZero(FrameRate))
364   Возвращает false
367 Записывает в RequestedSeekFrame значение FMath::FloorToInt(InTime * FrameRate)
369 Возвращает ApplyRequestedSeekFrame()
```

<a id="sym-257261"></a>

## UMediaStreamLocalPlayer::GetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 372 · function

```
int32 UMediaStreamLocalPlayer::GetRequestedSeekFrame() const
```

AST · строки 372–375

```
374 Возвращает RequestedSeekFrame
374 Операция — ;
```

<a id="sym-257262"></a>

## UMediaStreamLocalPlayer::SetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 377 · function

```
bool UMediaStreamLocalPlayer::SetRequestedSeekFrame(int32 InFrame)
```

AST · строки 377–382

```
379 Записывает в RequestedSeekFrame значение InFrame
381 Возвращает ApplyRequestedSeekFrame()
```

<a id="sym-257263"></a>

## UMediaStreamLocalPlayer::ApplyRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 384 · function

```
bool UMediaStreamLocalPlayer::ApplyRequestedSeekFrame()
```

AST · строки 384–400

```
386 Объявляет — bool bSuccess = false;
388 Если (RequestedSeekFrame >= 0 && IsValid(Player) && Player->SupportsSeeking())
390   Объявляет — const float FrameRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
392   Если (FrameRate > 0.f)
394     Записывает в bSuccess значение Player->Seek(FTimespan::FromSeconds(static_cast<float>(RequestedSeekFrame) / FrameRate))
398 Записывает в RequestedSeekFrame значение INDEX_NONE
399 Возвращает bSuccess
```

<a id="sym-257264"></a>

## UMediaStreamLocalPlayer::GetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 402 · function

```
EMediaStreamPlaybackState UMediaStreamLocalPlayer::GetPlaybackState() const
```

AST · строки 402–405

```
404 Возвращает PlaybackState
```

<a id="sym-257265"></a>

## UMediaStreamLocalPlayer::SetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 407 · function

```
bool UMediaStreamLocalPlayer::SetPlaybackState(EMediaStreamPlaybackState InState)
```

AST · строки 407–412

```
409 Записывает в PlaybackState значение InState
411 Возвращает ApplyPlaybackState()
```

<a id="sym-257266"></a>

## UMediaStreamLocalPlayer::ApplyPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 414 · function

```
bool UMediaStreamLocalPlayer::ApplyPlaybackState()
```

AST · строки 414–445

```
416 Если (IsValid(Player))
418   Выбор ветви — switch (PlaybackState)
420     Ветка EMediaStreamPlaybackState::Play
421       Если (UMediaTimeStampInfo* TimeStamp = Player->GetTimeStamp())
423         Объявляет — const float FrameRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
425         Если (!FMath::IsNearlyZero(FrameRate))
427           Объявляет — const double TotalTime = Player->GetDuration().GetTotalSeconds();
428           Объявляет — const double CurrentTime = TimeStamp->Time.GetTotalSeconds();
430           Если (!PlayerConfig.bLooping && FMath::Abs(TotalTime - CurrentTime) < (2.0 / FrameRate))
432             Вызывает Player->Seek(0)
437       Возвращает PlayerConfig.ApplyRate(*Player)
439     Ветка EMediaStreamPlaybackState::Pause
440       Возвращает Player->SetRate(0.f)
444 Возвращает false
```

<a id="sym-257267"></a>

## UMediaStreamLocalPlayer::GetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 447 · function

```
int32 UMediaStreamLocalPlayer::GetPlaylistIndex() const
```

AST · строки 447–450

```
449 Возвращает PlaylistIndex
```

<a id="sym-257268"></a>

## UMediaStreamLocalPlayer::ApplyPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 452 · function

```
bool UMediaStreamLocalPlayer::ApplyPlaylistIndex()
```

AST · строки 452–469

```
454 Если (IsValid(Player) && PlaylistIndex >= 0)
456   Если (UMediaPlaylist* Playlist = Player->GetPlaylist())
458     Если (Player->GetPlaylistIndex() != PlaylistIndex)
460       Возвращает Player->OpenPlaylistIndex(Playlist, PlaylistIndex)
464     Возвращает true
468 Возвращает false
```

<a id="sym-257269"></a>

## UMediaStreamLocalPlayer::GetPlaylistNum

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 471 · function

```
int32 UMediaStreamLocalPlayer::GetPlaylistNum() const
```

AST · строки 471–479

```
473 Если (UMediaPlaylist* Playlist = Player->GetPlaylist())
475   Возвращает Playlist->Num()
478 Возвращает 0
```

<a id="sym-257270"></a>

## UMediaStreamLocalPlayer::GetSourceStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 481 · function

```
UMediaStream * UMediaStreamLocalPlayer::GetSourceStream() const
```

Возвращает результат GetMediaStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает GetMediaStream()
```

<a id="sym-257271"></a>

## UMediaStreamLocalPlayer::OpenSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 486 · function

```
bool UMediaStreamLocalPlayer::OpenSource()
```

AST · строки 486–493

```
488 Записывает в bAllowOpenSource значение true
489 Записывает в bPlayerNeedsUpdate значение true
490 Вызывает InitPlayer()
492 Возвращает Player && !Player->IsClosed()
```

<a id="sym-257272"></a>

## UMediaStreamLocalPlayer::Play

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 495 · function

```
bool UMediaStreamLocalPlayer::Play()
```

Возвращает результат SetPlaybackState с аргументами EMediaStreamPlaybackState::Play. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает SetPlaybackState(EMediaStreamPlaybackState::Play)
```

<a id="sym-257273"></a>

## UMediaStreamLocalPlayer::Pause

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 500 · function

```
bool UMediaStreamLocalPlayer::Pause()
```

Возвращает результат SetPlaybackState с аргументами EMediaStreamPlaybackState::Pause. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает SetPlaybackState(EMediaStreamPlaybackState::Pause)
```

<a id="sym-257274"></a>

## UMediaStreamLocalPlayer::Rewind

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 505 · function

```
bool UMediaStreamLocalPlayer::Rewind()
```

Возвращает результат SetRequestedSeekTime с аргументами 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает SetRequestedSeekTime(0.f)
```

<a id="sym-257275"></a>

## UMediaStreamLocalPlayer::FastForward

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 510 · function

```
bool UMediaStreamLocalPlayer::FastForward()
```

AST · строки 510–518

```
512 Если (IsValid(Player))
514   Возвращает SetRequestedSeekTime(Player->GetDuration().GetTotalSeconds())
517 Возвращает false
```

<a id="sym-257276"></a>

## UMediaStreamLocalPlayer::Previous

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 520 · function

```
bool UMediaStreamLocalPlayer::Previous()
```

AST · строки 520–547

```
522 Объявляет — const int32 PlaylistNum = GetPlaylistNum();
524 Если (PlaylistNum < 1)
526   Возвращает false
529 Если (PlaylistNum == 1)
531   Возвращает Rewind()
534 Объявляет — const int32 NextIndex = GetPlaylistIndex() - 1;
536 Если (NextIndex < 0)
538   Если (GetPlayerConfig().bLooping)
540     Возвращает SetPlaylistIndex(PlaylistNum - 1)
543   Возвращает false
546 Возвращает SetPlaylistIndex(NextIndex)
```

<a id="sym-257277"></a>

## UMediaStreamLocalPlayer::Next

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 549 · function

```
bool UMediaStreamLocalPlayer::Next()
```

AST · строки 549–576

```
551 Объявляет — const int32 PlaylistNum = GetPlaylistNum();
553 Если (PlaylistNum < 1)
555   Возвращает false
558 Если (PlaylistNum == 1)
560   Возвращает Rewind()
563 Объявляет — const int32 NextIndex = GetPlaylistIndex() + 1;
565 Если (NextIndex >= PlaylistNum)
567   Если (GetPlayerConfig().bLooping)
569     Возвращает SetPlaylistIndex(0)
572   Возвращает false
575 Возвращает SetPlaylistIndex(NextIndex)
```

<a id="sym-257278"></a>

## UMediaStreamLocalPlayer::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 578 · function

```
bool UMediaStreamLocalPlayer::Close()
```

AST · строки 578–582

```
580 Вызывает DeinitPlayer()
581 Возвращает true
```

<a id="sym-257279"></a>

## UMediaStreamLocalPlayer::Initialize

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 584 · function

```
void UMediaStreamLocalPlayer::Initialize()
```

AST · строки 584–588

```
586 Вызывает InitTexture()
587 Вызывает InitPlayer()
```

<a id="sym-257280"></a>

## UMediaStreamLocalPlayer::InitTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 590 · function

```
void UMediaStreamLocalPlayer::InitTexture()
```

AST · строки 590–596

```
592 Если (IsValid(MediaTexture))
594   Вызывает ApplyTextureConfig()
```

<a id="sym-257281"></a>

## UMediaStreamLocalPlayer::DeinitTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 598 · function

```
void UMediaStreamLocalPlayer::DeinitTexture()
```

AST · строки 598–610

```
600 Если (IsValid(MediaTexture))
602   Объявляет — const bool bIsPlayerValid = IsValid(Player);
604   Вызывает MediaTexture->SetMediaPlayer(bIsPlayerValid ? Player : nullptr)
606   Ветка препроцессора — #if WITH_EDITOR
607     Вызывает MediaTexture->SetDefaultMediaPlayer(bIsPlayerValid ? Player : nullptr)
```

<a id="sym-257282"></a>

## UMediaStreamLocalPlayer::InitPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 612 · function

```
void UMediaStreamLocalPlayer::InitPlayer()
```

AST · строки 612–655

```
614 Объявляет — UMediaPlayer* CurrentPlayer = Player.Get();
616 Если (bPlayerNeedsUpdate || !IsValid(Player))
618   Ветка препроцессора — #if WITH_EDITOR
619     Записывает в Player значение FMediaStreamSchemeHandlerManager::Get().CreateOrUpdatePlayer({GetMediaStream(), Player.Get(), bIsPIE || bAllowOpenSource})
620     Ветка препроцессора — #else
621       Записывает в Player значение FMediaStreamSchemeHandlerManager::Get().CreateOrUpdatePlayer({GetMediaStream(), Player.Get(), bAllowOpenSource})
623   Записывает в bPlayerNeedsUpdate значение false
626 Если (CurrentPlayer != Player)
628   Вызывает UpdateSequencesWithCurrentPlayer()
631 Объявляет — const bool bIsPlayerValid = IsValid(Player);
633 Если (IsValid(MediaTexture))
635   Ветка препроцессора — #if WITH_EDITOR
636     Вызывает MediaTexture->SetDefaultMediaPlayer(bIsPlayerValid ? Player : nullptr)
639   Вызывает MediaTexture->UpdateResource()
642 Если (bIsPlayerValid)
644   Если (!Player->OnMediaOpened.Contains(this, GET_FUNCTION_NAME_CHECKED(UMediaStreamLocalPlayer, OnMediaOpened)))
646     Вызывает Player->OnMediaOpened.AddDynamic(this, &UMediaStreamLocalPlayer::OnMediaOpened)
649   Ветка препроцессора — #if WITH_EDITOR
650     Записывает в Player->AffectedByPIEHandling значение false
653   Вызывает ApplyPlayerConfig()
```

<a id="sym-257283"></a>

## UMediaStreamLocalPlayer::DeinitPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 657 · function

```
void UMediaStreamLocalPlayer::DeinitPlayer()
```

AST · строки 657–663

```
659 Если (Player && Player->IsValidLowLevel() && IsValid(Player))
661   Вызывает Player->Close()
```

<a id="sym-257284"></a>

## UMediaStreamLocalPlayer::OnMediaOpened

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 665 · function

```
void UMediaStreamLocalPlayer::OnMediaOpened(FString InOpenedUrl)
```

Передаёт управление ApplyPlayerConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает ApplyPlayerConfig()
```

<a id="sym-257285"></a>

## UMediaStreamLocalPlayer::UpdateSequencesWithCurrentPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.cpp, строка 670 · function

```
void UMediaStreamLocalPlayer::UpdateSequencesWithCurrentPlayer()
```

AST · строки 670–737

```
672 Объявляет — UMediaStream* MediaStream = GetMediaStream();
674 Если (!MediaStream)
676   Завершает вызов без значения
679 Перебор — for (UMovieSceneMediaSection* Section : TObjectRange<UMovieSceneMediaSection>())
681   Объявляет — const FGuid& ProxySource = Section->GetMediaSourceProxy().GetGuid();
683   Если (!ProxySource.IsValid())
685     Переходит к следующей итерации — continue;
688   Объявляет — UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(Section->GetOuter());
690   Если (!Track)
692     Переходит к следующей итерации — continue;
695   Объявляет — UMovieScene* MovieScene = Cast<UMovieScene>(Track->GetOuter());
697   Если (!MovieScene)
699     Переходит к следующей итерации — continue;
702   Объявляет — UMovieSceneSequence* MovieSequence = Cast<UMovieSceneSequence>(MovieScene->GetOuter());
704   Если (!MovieSequence)
706     Переходит к следующей итерации — continue;
709   Объявляет — UWorld* World = MovieSequence->GetWorld();
711   Если (!World)
713     Переходит к следующей итерации — continue;
716   Объявляет — const FMovieSceneBindingReferences* References = MovieSequence->GetBindingReferences();
718   Если (!References)
720     Переходит к следующей итерации — continue;
723   Объявляет — const UE::UniversalObjectLocator::FResolveParams ResolveParams(World);
725   Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObject;
726   Вызывает References->ResolveBinding(ProxySource, ResolveParams, BoundObject)
728   Если (BoundObject.IsEmpty() || BoundObject[0] != MediaStream)
730     Переходит к следующей итерации — continue;
733   Записывает в Section->bUseExternalMediaPlayer значение true
734   Записывает в Section->ExternalMediaPlayer значение Player
735   Вызывает Section->TryModify()
```

<a id="sym-257286"></a>

## UMediaStreamLocalPlayer::UMediaStreamLocalPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 24 · prototype

```
UMediaStreamLocalPlayer::UMediaStreamLocalPlayer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257287"></a>

## UMediaStreamLocalPlayer::BP_SetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 28 · function

```
void UMediaStreamLocalPlayer::BP_SetRequestedSeekTime(float InSeekTime)
```

Передаёт управление SetRequestedSeekTime с аргументами InSeekTime. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает SetRequestedSeekTime(InSeekTime)
```

<a id="sym-257288"></a>

## UMediaStreamLocalPlayer::BP_SetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 34 · function

```
void UMediaStreamLocalPlayer::BP_SetRequestedSeekFrame(int32 InSeekFrame)
```

Передаёт управление SetRequestedSeekFrame с аргументами InSeekFrame. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает SetRequestedSeekFrame(InSeekFrame)
```

<a id="sym-257289"></a>

## UMediaStreamLocalPlayer::BP_SetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 40 · function

```
void UMediaStreamLocalPlayer::BP_SetPlaybackState(EMediaStreamPlaybackState InState)
```

Передаёт управление SetPlaybackState с аргументами InState. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SetPlaybackState(InState)
```

<a id="sym-257290"></a>

## UMediaStreamLocalPlayer::BP_SetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 46 · function

```
void UMediaStreamLocalPlayer::BP_SetPlaylistIndex(int32 InIndex)
```

Передаёт управление SetPlaylistIndex с аргументами InIndex. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает SetPlaylistIndex(InIndex)
```

<a id="sym-257291"></a>

## UMediaStreamLocalPlayer::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 52 · prototype

```
UMediaStream * UMediaStreamLocalPlayer::GetMediaStream() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257236)

Комментарий исходника

```
~ Begin IMediaStreamPlayer
```

<a id="sym-257292"></a>

## UMediaStreamLocalPlayer::IsReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 53 · prototype

```
bool UMediaStreamLocalPlayer::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257237)

<a id="sym-257293"></a>

## UMediaStreamLocalPlayer::OnCreated

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 54 · prototype

```
void UMediaStreamLocalPlayer::OnCreated()
```

[Разбор связанной реализации](symbols-0258.md#sym-257238)

<a id="sym-257294"></a>

## UMediaStreamLocalPlayer::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 55 · prototype

```
void UMediaStreamLocalPlayer::OnSourceChanged(const FMediaStreamSource & InSource)
```

[Разбор связанной реализации](symbols-0258.md#sym-257248)

<a id="sym-257295"></a>

## UMediaStreamLocalPlayer::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 56 · prototype

```
UMediaTexture * UMediaStreamLocalPlayer::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257249)

<a id="sym-257296"></a>

## UMediaStreamLocalPlayer::GetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 57 · prototype

```
const FMediaStreamTextureConfig & UMediaStreamLocalPlayer::GetTextureConfig() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257250)

<a id="sym-257297"></a>

## UMediaStreamLocalPlayer::SetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 58 · prototype

```
void UMediaStreamLocalPlayer::SetTextureConfig(const FMediaStreamTextureConfig & InTextureConfig)
```

[Разбор связанной реализации](symbols-0258.md#sym-257251)

<a id="sym-257298"></a>

## UMediaStreamLocalPlayer::ApplyTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 59 · prototype

```
void UMediaStreamLocalPlayer::ApplyTextureConfig()
```

[Разбор связанной реализации](symbols-0258.md#sym-257252)

<a id="sym-257299"></a>

## UMediaStreamLocalPlayer::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 60 · prototype

```
UMediaPlayer * UMediaStreamLocalPlayer::GetPlayer() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257254)

<a id="sym-257300"></a>

## UMediaStreamLocalPlayer::HasValidPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 61 · prototype

```
bool UMediaStreamLocalPlayer::HasValidPlayer() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257255)

<a id="sym-257301"></a>

## UMediaStreamLocalPlayer::GetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 62 · prototype

```
const FMediaStreamPlayerConfig & UMediaStreamLocalPlayer::GetPlayerConfig() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257256)

<a id="sym-257302"></a>

## UMediaStreamLocalPlayer::SetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 63 · prototype

```
void UMediaStreamLocalPlayer::SetPlayerConfig(const FMediaStreamPlayerConfig & InPlayerConfig)
```

[Разбор связанной реализации](symbols-0258.md#sym-257257)

<a id="sym-257303"></a>

## UMediaStreamLocalPlayer::ApplyPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 64 · prototype

```
void UMediaStreamLocalPlayer::ApplyPlayerConfig()
```

[Разбор связанной реализации](symbols-0258.md#sym-257258)

<a id="sym-257304"></a>

## UMediaStreamLocalPlayer::SetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 65 · prototype

```
bool UMediaStreamLocalPlayer::SetPlaylistIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0258.md#sym-257253)

<a id="sym-257305"></a>

## UMediaStreamLocalPlayer::GetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 66 · prototype

```
float UMediaStreamLocalPlayer::GetRequestedSeekTime() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257259)

<a id="sym-257306"></a>

## UMediaStreamLocalPlayer::SetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 67 · prototype

```
bool UMediaStreamLocalPlayer::SetRequestedSeekTime(float InTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257260)

<a id="sym-257307"></a>

## UMediaStreamLocalPlayer::GetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 68 · prototype

```
int32 UMediaStreamLocalPlayer::GetRequestedSeekFrame() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257261)

<a id="sym-257308"></a>

## UMediaStreamLocalPlayer::SetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 69 · prototype

```
bool UMediaStreamLocalPlayer::SetRequestedSeekFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-0258.md#sym-257262)

<a id="sym-257309"></a>

## UMediaStreamLocalPlayer::GetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 70 · prototype

```
EMediaStreamPlaybackState UMediaStreamLocalPlayer::GetPlaybackState() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257264)

<a id="sym-257310"></a>

## UMediaStreamLocalPlayer::SetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 71 · prototype

```
bool UMediaStreamLocalPlayer::SetPlaybackState(EMediaStreamPlaybackState InState)
```

[Разбор связанной реализации](symbols-0258.md#sym-257265)

<a id="sym-257311"></a>

## UMediaStreamLocalPlayer::GetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 72 · prototype

```
int32 UMediaStreamLocalPlayer::GetPlaylistIndex() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257267)

<a id="sym-257312"></a>

## UMediaStreamLocalPlayer::GetPlaylistNum

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 73 · prototype

```
int32 UMediaStreamLocalPlayer::GetPlaylistNum() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257269)

<a id="sym-257313"></a>

## UMediaStreamLocalPlayer::GetSourceStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 74 · prototype

```
UMediaStream * UMediaStreamLocalPlayer::GetSourceStream() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257270)

<a id="sym-257314"></a>

## UMediaStreamLocalPlayer::OpenSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 75 · prototype

```
bool UMediaStreamLocalPlayer::OpenSource()
```

[Разбор связанной реализации](symbols-0258.md#sym-257271)

<a id="sym-257315"></a>

## UMediaStreamLocalPlayer::Play

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 76 · prototype

```
bool UMediaStreamLocalPlayer::Play()
```

[Разбор связанной реализации](symbols-0258.md#sym-257272)

<a id="sym-257316"></a>

## UMediaStreamLocalPlayer::Pause

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 77 · prototype

```
bool UMediaStreamLocalPlayer::Pause()
```

[Разбор связанной реализации](symbols-0258.md#sym-257273)

<a id="sym-257317"></a>

## UMediaStreamLocalPlayer::Rewind

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 78 · prototype

```
bool UMediaStreamLocalPlayer::Rewind()
```

[Разбор связанной реализации](symbols-0258.md#sym-257274)

<a id="sym-257318"></a>

## UMediaStreamLocalPlayer::FastForward

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 79 · prototype

```
bool UMediaStreamLocalPlayer::FastForward()
```

[Разбор связанной реализации](symbols-0258.md#sym-257275)

<a id="sym-257319"></a>

## UMediaStreamLocalPlayer::Previous

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 80 · prototype

```
bool UMediaStreamLocalPlayer::Previous()
```

[Разбор связанной реализации](symbols-0258.md#sym-257276)

<a id="sym-257320"></a>

## UMediaStreamLocalPlayer::Next

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 81 · prototype

```
bool UMediaStreamLocalPlayer::Next()
```

[Разбор связанной реализации](symbols-0258.md#sym-257277)

<a id="sym-257321"></a>

## UMediaStreamLocalPlayer::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 82 · prototype

```
bool UMediaStreamLocalPlayer::Close()
```

[Разбор связанной реализации](symbols-0258.md#sym-257278)

<a id="sym-257322"></a>

## UMediaStreamLocalPlayer::Deinitialize

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 83 · prototype

```
void UMediaStreamLocalPlayer::Deinitialize()
```

[Разбор связанной реализации](symbols-0258.md#sym-257239)

<a id="sym-257323"></a>

## UMediaStreamLocalPlayer::PreEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 88 · prototype

```
void UMediaStreamLocalPlayer::PreEditUndo()
```

[Разбор связанной реализации](symbols-0258.md#sym-257240)

<a id="sym-257324"></a>

## UMediaStreamLocalPlayer::PostEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 89 · prototype

```
void UMediaStreamLocalPlayer::PostEditUndo()
```

[Разбор связанной реализации](symbols-0258.md#sym-257241)

<a id="sym-257325"></a>

## UMediaStreamLocalPlayer::PostEditChangeProperty

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 90 · prototype

```
void UMediaStreamLocalPlayer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0258.md#sym-257242)

<a id="sym-257326"></a>

## UMediaStreamLocalPlayer::PostDuplicate

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 93 · prototype

```
void UMediaStreamLocalPlayer::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0258.md#sym-257243)

<a id="sym-257327"></a>

## UMediaStreamLocalPlayer::PostEditImport

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 94 · prototype

```
void UMediaStreamLocalPlayer::PostEditImport()
```

[Разбор связанной реализации](symbols-0258.md#sym-257244)

<a id="sym-257328"></a>

## UMediaStreamLocalPlayer::PostLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 95 · prototype

```
void UMediaStreamLocalPlayer::PostLoad()
```

[Разбор связанной реализации](symbols-0258.md#sym-257245)

<a id="sym-257329"></a>

## UMediaStreamLocalPlayer::PostNetReceive

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 96 · prototype

```
void UMediaStreamLocalPlayer::PostNetReceive()
```

[Разбор связанной реализации](symbols-0258.md#sym-257246)

<a id="sym-257330"></a>

## UMediaStreamLocalPlayer::BeginDestroy

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 97 · prototype

```
void UMediaStreamLocalPlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0258.md#sym-257247)

<a id="sym-257331"></a>

## UMediaStreamLocalPlayer::Initialize

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 155 · prototype

```
void UMediaStreamLocalPlayer::Initialize()
```

[Разбор связанной реализации](symbols-0258.md#sym-257279)

Комментарий исходника

```
Initializes all of the components of the Media Stream.
```

<a id="sym-257332"></a>

## UMediaStreamLocalPlayer::InitTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 160 · prototype

```
void UMediaStreamLocalPlayer::InitTexture()
```

[Разбор связанной реализации](symbols-0258.md#sym-257280)

Комментарий исходника

```
Initializes the Media Texture
```

<a id="sym-257333"></a>

## UMediaStreamLocalPlayer::DeinitTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 165 · prototype

```
void UMediaStreamLocalPlayer::DeinitTexture()
```

[Разбор связанной реализации](symbols-0258.md#sym-257281)

Комментарий исходника

```
Deinitializes the Media Texture
```

<a id="sym-257334"></a>

## UMediaStreamLocalPlayer::InitPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 170 · prototype

```
void UMediaStreamLocalPlayer::InitPlayer()
```

[Разбор связанной реализации](symbols-0258.md#sym-257282)

Комментарий исходника

```
Initializes the Media Player.
```

<a id="sym-257335"></a>

## UMediaStreamLocalPlayer::DeinitPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 175 · prototype

```
void UMediaStreamLocalPlayer::DeinitPlayer()
```

[Разбор связанной реализации](symbols-0258.md#sym-257283)

Комментарий исходника

```
Deinitializes the Media Player and clears the object.
```

<a id="sym-257336"></a>

## UMediaStreamLocalPlayer::ApplyRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 181 · prototype

```
bool UMediaStreamLocalPlayer::ApplyRequestedSeekFrame()
```

[Разбор связанной реализации](symbols-0258.md#sym-257263)

Комментарий исходника

```
Attempts to set the seek time on the currently active Media Player.
@return True if successful.
```

<a id="sym-257337"></a>

## UMediaStreamLocalPlayer::ApplyPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 188 · prototype

```
bool UMediaStreamLocalPlayer::ApplyPlaybackState()
```

[Разбор связанной реализации](symbols-0258.md#sym-257266)

Комментарий исходника

```
Will either set the current Rate from the player config or 0 for paused.
The player will be checked for valid rate values. The nearest possible rate will be chosen.
@return True if successful.
```

<a id="sym-257338"></a>

## UMediaStreamLocalPlayer::ApplyPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 194 · prototype

```
bool UMediaStreamLocalPlayer::ApplyPlaylistIndex()
```

[Разбор связанной реализации](symbols-0258.md#sym-257268)

Комментарий исходника

```
Attempts to set the playlist index on the Media Player.
@return True if successful.
```

<a id="sym-257339"></a>

## UMediaStreamLocalPlayer::OnMediaOpened

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 200 · prototype

```
void UMediaStreamLocalPlayer::OnMediaOpened(FString InOpenedUrl)
```

[Разбор связанной реализации](symbols-0258.md#sym-257284)

Комментарий исходника

```
Called when the player's media has opened.
```

<a id="sym-257340"></a>

## UMediaStreamLocalPlayer::UpdateSequencesWithCurrentPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamLocalPlayer.h, строка 202 · prototype

```
void UMediaStreamLocalPlayer::UpdateSequencesWithCurrentPlayer()
```

[Разбор связанной реализации](symbols-0258.md#sym-257285)

<a id="sym-257341"></a>

## UMediaStreamProxyPlayer::~UMediaStreamProxyPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 11 · function

```
UMediaStreamProxyPlayer::~UMediaStreamProxyPlayer()
```

Передаёт управление Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает Deinitialize()
```

<a id="sym-257342"></a>

## UMediaStreamProxyPlayer::GetProxyStreamSoft

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 16 · function

```
TSoftObjectPtr<UMediaStream> UMediaStreamProxyPlayer::GetProxyStreamSoft() const
```

AST · строки 16–19

```
18 Возвращает ProxyStreamSoft
```

<a id="sym-257343"></a>

## UMediaStreamProxyPlayer::GetSourceStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 21 · function

```
UMediaStream * UMediaStreamProxyPlayer::GetSourceStream() const
```

AST · строки 21–37

```
24 Если (ProxyStream != nullptr && ProxyStream == ProxyStreamSoft.Get())
26   Возвращает ProxyStream
29 Записывает в ProxyStream значение nullptr
31 Если (!ProxyStreamSoft.IsNull())
33   Записывает в ProxyStream значение ProxyStreamSoft.LoadSynchronous()
36 Возвращает ProxyStream
```

<a id="sym-257344"></a>

## UMediaStreamProxyPlayer::IsReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 39 · function

```
bool UMediaStreamProxyPlayer::IsReadOnly() const
```

AST · строки 39–42

```
41 Возвращает bReadOnly
```

<a id="sym-257345"></a>

## UMediaStreamProxyPlayer::SetReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 44 · function

```
void UMediaStreamProxyPlayer::SetReadOnly(bool bInReadOnly)
```

Выполняет присваивание bReadOnly из bInReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в bReadOnly значение bInReadOnly
```

<a id="sym-257346"></a>

## UMediaStreamProxyPlayer::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 49 · function

```
UMediaStream * UMediaStreamProxyPlayer::GetMediaStream() const
```

AST · строки 49–57

```
51 Если (UObjectInitialized())
53   Возвращает Cast<UMediaStream>(GetOuter())
56 Возвращает nullptr
```

<a id="sym-257347"></a>

## UMediaStreamProxyPlayer::Deinitialize

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 59 · function

```
void UMediaStreamProxyPlayer::Deinitialize()
```

AST · строки 59–63

```
61 Вызывает ProxyStreamSoft.Reset()
62 Записывает в ProxyStream значение nullptr
```

<a id="sym-257348"></a>

## UMediaStreamProxyPlayer::PostEditChangeProperty

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 66 · function

```
void UMediaStreamProxyPlayer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 66–74

```
68 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
70 Если (UMediaStream* MediaStream = GetMediaStream())
72   Вызывает MediaStream->GetOnPlayerChanged().Broadcast(MediaStream)
```

<a id="sym-257349"></a>

## UMediaStreamProxyPlayer::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 77 · function

```
void UMediaStreamProxyPlayer::OnSourceChanged(const FMediaStreamSource & InSource)
```

AST · строки 77–90

```
79 Вызывает ProxyStreamSoft.Reset()
80 Записывает в ProxyStream значение nullptr
82 Если (InSource.Scheme == FMediaStreamAssetSchemeHandler::Scheme)
84   Если (IsValid(InSource.Object) && InSource.Object->GetClass() == UMediaStream::StaticClass())
87     Записывает в ProxyStreamSoft значение Cast<UMediaStream>(InSource.Object)
```

<a id="sym-257350"></a>

## UMediaStreamProxyPlayer::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 92 · function

```
UMediaTexture * UMediaStreamProxyPlayer::GetMediaTexture() const
```

AST · строки 92–103

```
94 Если (UMediaStream* MediaStream = GetSourceStream())
96   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
98     Возвращает MediaStreamPlayer->GetMediaTexture()
102 Возвращает nullptr
```

<a id="sym-257351"></a>

## UMediaStreamProxyPlayer::GetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 105 · function

```
const FMediaStreamTextureConfig & UMediaStreamProxyPlayer::GetTextureConfig() const
```

Границы Ctags · строки 105–118

```
107 Если (UMediaStream* MediaStream = GetSourceStream())
109   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
111     Возвращает MediaStreamPlayer->GetTextureConfig()
115 Объявляет — static const FMediaStreamTextureConfig Config;
117 Возвращает Config
```

<a id="sym-257352"></a>

## UMediaStreamProxyPlayer::SetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 120 · function

```
void UMediaStreamProxyPlayer::SetTextureConfig(const FMediaStreamTextureConfig & InTextureConfig)
```

AST · строки 120–132

```
122 Если (!bReadOnly)
124   Если (UMediaStream* MediaStream = GetSourceStream())
126     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
128       Вызывает MediaStreamPlayer->SetTextureConfig(InTextureConfig)
```

<a id="sym-257353"></a>

## UMediaStreamProxyPlayer::ApplyTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 134 · function

```
void UMediaStreamProxyPlayer::ApplyTextureConfig()
```

AST · строки 134–146

```
136 Если (!bReadOnly)
138   Если (UMediaStream* MediaStream = GetSourceStream())
140     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
142       Вызывает MediaStreamPlayer->ApplyTextureConfig()
```

<a id="sym-257354"></a>

## UMediaStreamProxyPlayer::OnCreated

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 148 · function

```
void UMediaStreamProxyPlayer::OnCreated()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-257355"></a>

## UMediaStreamProxyPlayer::SetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 152 · function

```
bool UMediaStreamProxyPlayer::SetPlaylistIndex(int32 InIndex)
```

AST · строки 152–166

```
154 Если (!bReadOnly)
156   Если (UMediaStream* MediaStream = GetSourceStream())
158     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
160       Возвращает MediaStreamPlayer->SetPlaylistIndex(InIndex)
165 Возвращает false
```

<a id="sym-257356"></a>

## UMediaStreamProxyPlayer::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 168 · function

```
UMediaPlayer * UMediaStreamProxyPlayer::GetPlayer() const
```

AST · строки 168–179

```
170 Если (UMediaStream* MediaStream = GetSourceStream())
172   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
174     Возвращает MediaStreamPlayer->GetPlayer()
178 Возвращает nullptr
```

<a id="sym-257357"></a>

## UMediaStreamProxyPlayer::HasValidPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 181 · function

```
bool UMediaStreamProxyPlayer::HasValidPlayer() const
```

AST · строки 181–192

```
183 Если (UMediaStream* MediaStream = GetSourceStream())
185   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
187     Возвращает MediaStreamPlayer->HasValidPlayer()
191 Возвращает false
```

<a id="sym-257358"></a>

## UMediaStreamProxyPlayer::GetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 194 · function

```
const FMediaStreamPlayerConfig & UMediaStreamProxyPlayer::GetPlayerConfig() const
```

Границы Ctags · строки 194–207

```
196 Если (UMediaStream* MediaStream = GetSourceStream())
198   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
200     Возвращает MediaStreamPlayer->GetPlayerConfig()
204 Объявляет — static const FMediaStreamPlayerConfig Config;
206 Возвращает Config
```

<a id="sym-257359"></a>

## UMediaStreamProxyPlayer::SetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 209 · function

```
void UMediaStreamProxyPlayer::SetPlayerConfig(const FMediaStreamPlayerConfig & InPlayerConfig)
```

AST · строки 209–221

```
211 Если (!bReadOnly)
213   Если (UMediaStream* MediaStream = GetSourceStream())
215     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
217       Возвращает MediaStreamPlayer->SetPlayerConfig(InPlayerConfig)
```

<a id="sym-257360"></a>

## UMediaStreamProxyPlayer::ApplyPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 223 · function

```
void UMediaStreamProxyPlayer::ApplyPlayerConfig()
```

AST · строки 223–235

```
225 Если (!bReadOnly)
227   Если (UMediaStream* MediaStream = GetSourceStream())
229     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
231       Вызывает MediaStreamPlayer->ApplyPlayerConfig()
```

<a id="sym-257361"></a>

## UMediaStreamProxyPlayer::GetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 237 · function

```
float UMediaStreamProxyPlayer::GetRequestedSeekTime() const
```

AST · строки 237–248

```
239 Если (UMediaStream* MediaStream = GetSourceStream())
241   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
243     Возвращает MediaStreamPlayer->GetRequestedSeekTime()
247 Возвращает 0.f
```

<a id="sym-257362"></a>

## UMediaStreamProxyPlayer::SetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 250 · function

```
bool UMediaStreamProxyPlayer::SetRequestedSeekTime(float InTime)
```

AST · строки 250–264

```
252 Если (!bReadOnly)
254   Если (UMediaStream* MediaStream = GetSourceStream())
256     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
258       Возвращает MediaStreamPlayer->SetRequestedSeekTime(InTime)
263 Возвращает false
```

<a id="sym-257363"></a>

## UMediaStreamProxyPlayer::GetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 266 · function

```
int32 UMediaStreamProxyPlayer::GetRequestedSeekFrame() const
```

AST · строки 266–277

```
268 Если (UMediaStream* MediaStream = GetSourceStream())
270   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
272     Возвращает MediaStreamPlayer->GetRequestedSeekFrame()
276 Возвращает 0
```

<a id="sym-257364"></a>

## UMediaStreamProxyPlayer::SetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 279 · function

```
bool UMediaStreamProxyPlayer::SetRequestedSeekFrame(int32 InFrame)
```

AST · строки 279–293

```
281 Если (!bReadOnly)
283   Если (UMediaStream* MediaStream = GetSourceStream())
285     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
287       Возвращает MediaStreamPlayer->SetRequestedSeekFrame(InFrame)
292 Возвращает false
```

<a id="sym-257365"></a>

## UMediaStreamProxyPlayer::GetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 295 · function

```
EMediaStreamPlaybackState UMediaStreamProxyPlayer::GetPlaybackState() const
```

AST · строки 295–306

```
297 Если (UMediaStream* MediaStream = GetSourceStream())
299   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
301     Возвращает MediaStreamPlayer->GetPlaybackState()
305 Возвращает EMediaStreamPlaybackState::Play
```

<a id="sym-257366"></a>

## UMediaStreamProxyPlayer::SetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 308 · function

```
bool UMediaStreamProxyPlayer::SetPlaybackState(EMediaStreamPlaybackState InState)
```

AST · строки 308–322

```
310 Если (!bReadOnly)
312   Если (UMediaStream* MediaStream = GetSourceStream())
314     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
316       Возвращает MediaStreamPlayer->SetPlaybackState(InState)
321 Возвращает false
```

<a id="sym-257367"></a>

## UMediaStreamProxyPlayer::GetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 324 · function

```
int32 UMediaStreamProxyPlayer::GetPlaylistIndex() const
```

AST · строки 324–335

```
326 Если (UMediaStream* MediaStream = GetSourceStream())
328   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
330     Возвращает MediaStreamPlayer->GetPlaylistIndex()
334 Возвращает -1
```

<a id="sym-257368"></a>

## UMediaStreamProxyPlayer::GetPlaylistNum

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 337 · function

```
int32 UMediaStreamProxyPlayer::GetPlaylistNum() const
```

AST · строки 337–348

```
339 Если (UMediaStream* MediaStream = GetSourceStream())
341   Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
343     Возвращает MediaStreamPlayer->GetPlaylistNum()
347 Возвращает -1
```

<a id="sym-257369"></a>

## UMediaStreamProxyPlayer::OpenSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 350 · function

```
bool UMediaStreamProxyPlayer::OpenSource()
```

AST · строки 350–364

```
352 Если (!bReadOnly)
354   Если (UMediaStream* MediaStream = GetSourceStream())
356     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
358       Возвращает MediaStreamPlayer->OpenSource()
363 Возвращает false
```

<a id="sym-257370"></a>

## UMediaStreamProxyPlayer::Play

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 366 · function

```
bool UMediaStreamProxyPlayer::Play()
```

AST · строки 366–380

```
368 Если (!bReadOnly)
370   Если (UMediaStream* MediaStream = GetSourceStream())
372     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
374       Возвращает MediaStreamPlayer->Play()
379 Возвращает false
```

<a id="sym-257371"></a>

## UMediaStreamProxyPlayer::Pause

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 382 · function

```
bool UMediaStreamProxyPlayer::Pause()
```

AST · строки 382–396

```
384 Если (!bReadOnly)
386   Если (UMediaStream* MediaStream = GetSourceStream())
388     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
390       Возвращает MediaStreamPlayer->Pause()
395 Возвращает false
```

<a id="sym-257372"></a>

## UMediaStreamProxyPlayer::Rewind

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 398 · function

```
bool UMediaStreamProxyPlayer::Rewind()
```

AST · строки 398–412

```
400 Если (!bReadOnly)
402   Если (UMediaStream* MediaStream = GetSourceStream())
404     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
406       Возвращает MediaStreamPlayer->Rewind()
411 Возвращает false
```

<a id="sym-257373"></a>

## UMediaStreamProxyPlayer::FastForward

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 414 · function

```
bool UMediaStreamProxyPlayer::FastForward()
```

AST · строки 414–428

```
416 Если (!bReadOnly)
418   Если (UMediaStream* MediaStream = GetSourceStream())
420     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
422       Возвращает MediaStreamPlayer->FastForward()
427 Возвращает false
```

<a id="sym-257374"></a>

## UMediaStreamProxyPlayer::Previous

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 430 · function

```
bool UMediaStreamProxyPlayer::Previous()
```

AST · строки 430–444

```
432 Если (!bReadOnly)
434   Если (UMediaStream* MediaStream = GetSourceStream())
436     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
438       Возвращает MediaStreamPlayer->Previous()
443 Возвращает false
```

<a id="sym-257375"></a>

## UMediaStreamProxyPlayer::Next

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 446 · function

```
bool UMediaStreamProxyPlayer::Next()
```

AST · строки 446–460

```
448 Если (!bReadOnly)
450   Если (UMediaStream* MediaStream = GetSourceStream())
452     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
454       Возвращает MediaStreamPlayer->Next()
459 Возвращает false
```

<a id="sym-257376"></a>

## UMediaStreamProxyPlayer::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.cpp, строка 462 · function

```
bool UMediaStreamProxyPlayer::Close()
```

AST · строки 462–476

```
464 Если (!bReadOnly)
466   Если (UMediaStream* MediaStream = GetSourceStream())
468     Если (TScriptInterface<IMediaStreamPlayer> MediaStreamPlayer = MediaStream->GetPlayer())
470       Возвращает MediaStreamPlayer->Close()
475 Возвращает false
```

<a id="sym-257377"></a>

## UMediaStreamProxyPlayer::GetProxyStreamSoft

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 22 · prototype

```
TSoftObjectPtr<UMediaStream> UMediaStreamProxyPlayer::GetProxyStreamSoft() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257342)

<a id="sym-257378"></a>

## UMediaStreamProxyPlayer::SetReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 25 · prototype

```
void UMediaStreamProxyPlayer::SetReadOnly(bool bInReadOnly)
```

[Разбор связанной реализации](symbols-0258.md#sym-257345)

<a id="sym-257379"></a>

## UMediaStreamProxyPlayer::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 28 · prototype

```
UMediaStream * UMediaStreamProxyPlayer::GetMediaStream() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257346)

Комментарий исходника

```
~ Begin IMediaStreamPlayer
```

<a id="sym-257380"></a>

## UMediaStreamProxyPlayer::IsReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 29 · prototype

```
bool UMediaStreamProxyPlayer::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257344)

<a id="sym-257381"></a>

## UMediaStreamProxyPlayer::OnCreated

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 30 · prototype

```
void UMediaStreamProxyPlayer::OnCreated()
```

[Разбор связанной реализации](symbols-0258.md#sym-257354)

<a id="sym-257382"></a>

## UMediaStreamProxyPlayer::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 31 · prototype

```
void UMediaStreamProxyPlayer::OnSourceChanged(const FMediaStreamSource & InSource)
```

[Разбор связанной реализации](symbols-0258.md#sym-257349)

<a id="sym-257383"></a>

## UMediaStreamProxyPlayer::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 32 · prototype

```
UMediaTexture * UMediaStreamProxyPlayer::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257350)

<a id="sym-257384"></a>

## UMediaStreamProxyPlayer::GetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 33 · prototype

```
const FMediaStreamTextureConfig & UMediaStreamProxyPlayer::GetTextureConfig() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257351)

<a id="sym-257385"></a>

## UMediaStreamProxyPlayer::SetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 34 · prototype

```
void UMediaStreamProxyPlayer::SetTextureConfig(const FMediaStreamTextureConfig & InTextureConfig)
```

[Разбор связанной реализации](symbols-0258.md#sym-257352)

<a id="sym-257386"></a>

## UMediaStreamProxyPlayer::ApplyTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 35 · prototype

```
void UMediaStreamProxyPlayer::ApplyTextureConfig()
```

[Разбор связанной реализации](symbols-0258.md#sym-257353)

<a id="sym-257387"></a>

## UMediaStreamProxyPlayer::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 36 · prototype

```
UMediaPlayer * UMediaStreamProxyPlayer::GetPlayer() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257356)

<a id="sym-257388"></a>

## UMediaStreamProxyPlayer::HasValidPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 37 · prototype

```
bool UMediaStreamProxyPlayer::HasValidPlayer() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257357)

<a id="sym-257389"></a>

## UMediaStreamProxyPlayer::GetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 38 · prototype

```
const FMediaStreamPlayerConfig & UMediaStreamProxyPlayer::GetPlayerConfig() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257358)

<a id="sym-257390"></a>

## UMediaStreamProxyPlayer::SetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 39 · prototype

```
void UMediaStreamProxyPlayer::SetPlayerConfig(const FMediaStreamPlayerConfig & InPlayerConfig)
```

[Разбор связанной реализации](symbols-0258.md#sym-257359)

<a id="sym-257391"></a>

## UMediaStreamProxyPlayer::ApplyPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 40 · prototype

```
void UMediaStreamProxyPlayer::ApplyPlayerConfig()
```

[Разбор связанной реализации](symbols-0258.md#sym-257360)

<a id="sym-257392"></a>

## UMediaStreamProxyPlayer::SetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 41 · prototype

```
bool UMediaStreamProxyPlayer::SetPlaylistIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0258.md#sym-257355)

<a id="sym-257393"></a>

## UMediaStreamProxyPlayer::GetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 42 · prototype

```
float UMediaStreamProxyPlayer::GetRequestedSeekTime() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257361)

<a id="sym-257394"></a>

## UMediaStreamProxyPlayer::SetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 43 · prototype

```
bool UMediaStreamProxyPlayer::SetRequestedSeekTime(float InTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257362)

<a id="sym-257395"></a>

## UMediaStreamProxyPlayer::GetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 44 · prototype

```
int32 UMediaStreamProxyPlayer::GetRequestedSeekFrame() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257363)

<a id="sym-257396"></a>

## UMediaStreamProxyPlayer::SetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 45 · prototype

```
bool UMediaStreamProxyPlayer::SetRequestedSeekFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-0258.md#sym-257364)

<a id="sym-257397"></a>

## UMediaStreamProxyPlayer::GetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 46 · prototype

```
EMediaStreamPlaybackState UMediaStreamProxyPlayer::GetPlaybackState() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257365)

<a id="sym-257398"></a>

## UMediaStreamProxyPlayer::SetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 47 · prototype

```
bool UMediaStreamProxyPlayer::SetPlaybackState(EMediaStreamPlaybackState InState)
```

[Разбор связанной реализации](symbols-0258.md#sym-257366)

<a id="sym-257399"></a>

## UMediaStreamProxyPlayer::GetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 48 · prototype

```
int32 UMediaStreamProxyPlayer::GetPlaylistIndex() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257367)

<a id="sym-257400"></a>

## UMediaStreamProxyPlayer::GetPlaylistNum

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 49 · prototype

```
int32 UMediaStreamProxyPlayer::GetPlaylistNum() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257368)

<a id="sym-257401"></a>

## UMediaStreamProxyPlayer::GetSourceStream

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 50 · prototype

```
UMediaStream * UMediaStreamProxyPlayer::GetSourceStream() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257343)

<a id="sym-257402"></a>

## UMediaStreamProxyPlayer::OpenSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 51 · prototype

```
bool UMediaStreamProxyPlayer::OpenSource()
```

[Разбор связанной реализации](symbols-0258.md#sym-257369)

<a id="sym-257403"></a>

## UMediaStreamProxyPlayer::Play

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 52 · prototype

```
bool UMediaStreamProxyPlayer::Play()
```

[Разбор связанной реализации](symbols-0258.md#sym-257370)

<a id="sym-257404"></a>

## UMediaStreamProxyPlayer::Pause

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 53 · prototype

```
bool UMediaStreamProxyPlayer::Pause()
```

[Разбор связанной реализации](symbols-0258.md#sym-257371)

<a id="sym-257405"></a>

## UMediaStreamProxyPlayer::Rewind

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 54 · prototype

```
bool UMediaStreamProxyPlayer::Rewind()
```

[Разбор связанной реализации](symbols-0258.md#sym-257372)

<a id="sym-257406"></a>

## UMediaStreamProxyPlayer::FastForward

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 55 · prototype

```
bool UMediaStreamProxyPlayer::FastForward()
```

[Разбор связанной реализации](symbols-0258.md#sym-257373)

<a id="sym-257407"></a>

## UMediaStreamProxyPlayer::Previous

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 56 · prototype

```
bool UMediaStreamProxyPlayer::Previous()
```

[Разбор связанной реализации](symbols-0258.md#sym-257374)

<a id="sym-257408"></a>

## UMediaStreamProxyPlayer::Next

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 57 · prototype

```
bool UMediaStreamProxyPlayer::Next()
```

[Разбор связанной реализации](symbols-0258.md#sym-257375)

<a id="sym-257409"></a>

## UMediaStreamProxyPlayer::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 58 · prototype

```
bool UMediaStreamProxyPlayer::Close()
```

[Разбор связанной реализации](symbols-0258.md#sym-257376)

<a id="sym-257410"></a>

## UMediaStreamProxyPlayer::Deinitialize

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 59 · prototype

```
void UMediaStreamProxyPlayer::Deinitialize()
```

[Разбор связанной реализации](symbols-0258.md#sym-257347)

<a id="sym-257411"></a>

## UMediaStreamProxyPlayer::PostEditChangeProperty

Plugins/Experimental/MediaStream/Source/MediaStream/Private/Players/MediaStreamProxyPlayer.h, строка 64 · prototype

```
void UMediaStreamProxyPlayer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0258.md#sym-257348)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-257412"></a>

## FMediaStreamAssetSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 23 · function

```
FMediaStreamSource FMediaStreamAssetSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

AST · строки 23–53

```
25 Объявляет — FMediaStreamSource Source;
27 Если (!IsValid(InOuter))
29   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamAssetSchemeHandler::CreateSource")
30   Возвращает Source
33 Записывает в Source.Scheme значение Scheme
35 Объявляет — UObject* Asset = ResolveAsset(InPath);
37 Если (!IsValid(Asset))
39   Возвращает Source
42 Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(Asset);
44 Если (!MediaSource)
46   Возвращает Source
49 Записывает в Source.Path значение InPath
50 Записывает в Source.Object значение MediaSource
52 Возвращает Source
```

<a id="sym-257413"></a>

## FMediaStreamAssetSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 55 · function

```
UMediaPlayer * FMediaStreamAssetSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

AST · строки 55–72

```
57 Если (!IsValid(InParams.MediaStream))
59   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamAssetSchemeHandler::CreateOrUpdatePlayer")
60   Возвращает nullptr
63 Объявляет — const FMediaStreamSource& Source = InParams.MediaStream->GetSource();
65 Если (!IsValid(Source.Object))
67   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Asset in FMediaStreamAssetSchemeHandler::CreateOrUpdatePlayer")
68   Возвращает nullptr
71 Возвращает FMediaStreamObjectHandlerManager::Get().CreateOrUpdatePlayer(InParams << Source.Object)
```

<a id="sym-257414"></a>

## FMediaStreamAssetSchemeHandler::ResolveAsset

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 74 · function

```
UObject * FMediaStreamAssetSchemeHandler::ResolveAsset(const FString & InPath)
```

AST · строки 74–100

```
76 Объявляет — FSoftObjectPath SoftPath = InPath;
78 Если (!UMediaStreamSourceBlueprintLibrary::IsAssetSoftPathValid(SoftPath))
80   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Asset Path in FMediaStreamAssetSchemeHandler::ResolveAsset [%ls]", *InPath)
81   Возвращает nullptr
84 Объявляет — TSoftObjectPtr<UObject> SoftObjectPtr(SoftPath);
85 Объявляет — UObject* Asset = SoftObjectPtr.LoadSynchronous();
87 Если (!IsValid(Asset))
89   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Asset in FMediaStreamAssetSchemeHandler::ResolveAsset [%ls]", *InPath)
90   Возвращает nullptr
93 Если (!FMediaStreamObjectHandlerManager::Get().CanHandleObject(Asset))
95   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Asset Class in FMediaStreamAssetSchemeHandler::CreateSource [%ls]", *InPath)
96   Возвращает nullptr
99 Возвращает Asset
```

<a id="sym-257415"></a>

## FMediaStreamAssetSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 103 · function

```
void FMediaStreamAssetSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

Передаёт управление AddAssetSelector с аргументами InMediaStream, InOutCustomWidgets. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AddAssetSelector(InMediaStream, InOutCustomWidgets)
```

<a id="sym-257416"></a>

## FMediaStreamAssetSchemeHandler::AddAssetSelector

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 108 · function

```
void FMediaStreamAssetSchemeHandler::AddAssetSelector(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

AST · строки 108–129

```
110 Если (!IsValid(InMediaStream))
112   Завершает вызов без значения
115 Объявляет — TWeakObjectPtr<UMediaStream> MediaStreamWeak = InMediaStream;
117 Вызывает InOutCustomWidgets.CustomRows.Add({ LOCTEXT("Asset", "Asset"), SNew(SObjectPropertyEntryBox) .ObjectPath_Static(&FMediaStreamSchemeHandlerLibrary::GetPath, MediaStreamWeak) .OnObjectChanged(this, &FMediaStreamAssetSchemeHandler::OnAssetSelected, MediaStreamWeak) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .DisplayThumbnail(true) .AllowedClass(UMediaSource::StaticClass()), /* Enabled */ true, TAttribute<EVisibility>::CreateSP(this, &FMediaStreamAssetSchemeHandler::GetAssetSelectorVisibility, MediaStreamWeak), FMediaStreamSource::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMediaStreamSource, Object)) })
```

<a id="sym-257417"></a>

## FMediaStreamAssetSchemeHandler::GetAssetSelectorVisibility

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 131 · function

```
EVisibility FMediaStreamAssetSchemeHandler::GetAssetSelectorVisibility(TWeakObjectPtr<UMediaStream> InMediaStreamWeak) const
```

AST · строки 131–139

```
133 Если (FMediaStreamSchemeHandlerLibrary::GetScheme(InMediaStreamWeak) == Scheme)
135   Возвращает EVisibility::Visible
138 Возвращает EVisibility::Collapsed
```

<a id="sym-257418"></a>

## FMediaStreamAssetSchemeHandler::OnAssetSelected

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.cpp, строка 141 · function

```
void FMediaStreamAssetSchemeHandler::OnAssetSelected(const FAssetData & InAssetData,TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

AST · строки 141–144

```
143 Вызывает FMediaStreamSchemeHandlerLibrary::SetSource(InMediaStreamWeak, Scheme, InAssetData.GetSoftObjectPath().ToString())
```

<a id="sym-257419"></a>

## FMediaStreamAssetSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 20 · prototype

```
FMediaStreamSource FMediaStreamAssetSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257412)

Комментарий исходника

```
~ Begin IMediaStreamSchemeHandler
```

<a id="sym-257420"></a>

## FMediaStreamAssetSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 21 · prototype

```
UMediaPlayer * FMediaStreamAssetSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257413)

<a id="sym-257421"></a>

## FMediaStreamAssetSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 24 · prototype

```
void FMediaStreamAssetSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257415)

<a id="sym-257422"></a>

## FMediaStreamAssetSchemeHandler::ResolveAsset

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 29 · prototype

```
UObject * FMediaStreamAssetSchemeHandler::ResolveAsset(const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257414)

<a id="sym-257423"></a>

## FMediaStreamAssetSchemeHandler::AddAssetSelector

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 32 · prototype

```
void FMediaStreamAssetSchemeHandler::AddAssetSelector(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257416)

<a id="sym-257424"></a>

## FMediaStreamAssetSchemeHandler::GetAssetSelectorVisibility

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 34 · prototype

```
EVisibility FMediaStreamAssetSchemeHandler::GetAssetSelectorVisibility(TWeakObjectPtr<UMediaStream> InMediaStreamWeak) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257417)

<a id="sym-257425"></a>

## FMediaStreamAssetSchemeHandler::OnAssetSelected

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamAssetSchemeHandler.h, строка 36 · prototype

```
void FMediaStreamAssetSchemeHandler::OnAssetSelected(const FAssetData & InAssetData,TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257418)

<a id="sym-257426"></a>

## FMediaStreamFileSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 23 · function

```
FMediaStreamSource FMediaStreamFileSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

AST · строки 23–46

```
25 Объявляет — FMediaStreamSource Source;
27 Если (!IsValid(InOuter))
29   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamFileSchemeHandler::CreateSource")
30   Возвращает Source
33 Записывает в Source.Scheme значение Scheme
35 Объявляет — UMediaSource* MediaSource = CreateMediaSource(InOuter, InPath);
37 Если (!MediaSource)
39   Возвращает Source
42 Записывает в Source.Path значение InPath
43 Записывает в Source.Object значение MediaSource
45 Возвращает Source
```

<a id="sym-257427"></a>

## FMediaStreamFileSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 48 · function

```
UMediaPlayer * FMediaStreamFileSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

AST · строки 48–77

```
50 Если (!IsValid(InParams.MediaStream))
52   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamFileSchemeHandler::CreateOrUpdatePlayer")
53   Возвращает nullptr
56 Объявляет — UObject* MediaObject = InParams.MediaStream->GetSource().Object;
58 Если (!IsValid(MediaObject))
60   Записывает в MediaObject значение CreateMediaSource(InParams.MediaStream, InParams.MediaStream->GetSource().Path)
62   Если (!IsValid(MediaObject))
64     Возвращает nullptr
68 Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(MediaObject);
70 Если (!IsValid(MediaSource))
72   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Path in FMediaStreamFileSchemeHandler::CreateOrUpdatePlayer [%ls]", *MediaObject->GetClass()->GetName())
73   Возвращает nullptr
76 Возвращает FMediaStreamObjectHandlerManager::Get().CreateOrUpdatePlayer(InParams << MediaSource)
```

<a id="sym-257428"></a>

## FMediaStreamFileSchemeHandler::ResolveFilePath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 79 · function

```
FString FMediaStreamFileSchemeHandler::ResolveFilePath(const FString & InPath)
```

AST · строки 79–108

```
81 Объявляет — FString FilePath = InPath;
83 Если (IFileManager::Get().FileExists(*FilePath))
85   Возвращает FilePath
88 Объявляет — const FString ProjectPath = FPaths::GetProjectFilePath();
89 Записывает в FilePath значение FPaths::Combine(ProjectPath, InPath)
91 Если (IFileManager::Get().FileExists(*FilePath))
93   Возвращает FilePath
96 Объявляет — const FString EnginePath = FPaths::EngineDir();
97 Записывает в FilePath значение FPaths::Combine(EnginePath, InPath)
99 Если (IFileManager::Get().FileExists(*FilePath))
101   Возвращает FilePath
105 Вызывает UE_LOGF(LogMediaStream, Display, "Invalid File Path in FMediaStreamFileSchemeHandler::ResolveFilePath [%ls]", *InPath)
107 Возвращает FString()
```

<a id="sym-257429"></a>

## FMediaStreamFileSchemeHandler::CreateMediaSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 110 · function

```
UMediaSource * FMediaStreamFileSchemeHandler::CreateMediaSource(UObject * InOuter,const FString & InPath)
```

AST · строки 110–128

```
112 Объявляет — const FString FilePath = ResolveFilePath(InPath);
114 Если (FilePath.IsEmpty())
116   Возвращает nullptr
119 Объявляет — UMediaSource* MediaSource = UMediaSource::SpawnMediaSourceForString(FilePath, InOuter);
121 Если (!MediaSource)
123   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Path in FMediaStreamFileSchemeHandler::CreateMediaSource [%ls]", *FilePath)
124   Возвращает nullptr
127 Возвращает MediaSource
```

<a id="sym-257430"></a>

## FMediaStreamFileSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 131 · function

```
void FMediaStreamFileSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

Передаёт управление AddFileSelector с аргументами InMediaStream, InOutCustomWidgets. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает AddFileSelector(InMediaStream, InOutCustomWidgets)
```

<a id="sym-257431"></a>

## FMediaStreamFileSchemeHandler::AddFileSelector

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 136 · function

```
void FMediaStreamFileSchemeHandler::AddFileSelector(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

AST · строки 136–159

```
138 Если (!IsValid(InMediaStream))
140   Завершает вызов без значения
143 Объявляет — TWeakObjectPtr<UMediaStream> MediaStreamWeak = InMediaStream;
145 Вызывает InOutCustomWidgets.CustomRows.Add({ LOCTEXT("FilePath", "File Path"), SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath_Static(&FMediaStreamSchemeHandlerLibrary::GetPath, MediaStreamWeak) .FileTypeFilter(TEXT("All files (*.*)|*.*")) .OnPathPicked(this, &FMediaStreamFileSchemeHandler::OnFilePicked, MediaStreamWeak), /* Enabled */ true, TAttribute<EVisibility>::CreateSP(this, &FMediaStreamFileSchemeHandler::GetFileSelectorVisibility, MediaStreamWeak), FMediaStreamSource::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMediaStreamSource, Path)) })
```

<a id="sym-257432"></a>

## FMediaStreamFileSchemeHandler::GetFileSelectorVisibility

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 161 · function

```
EVisibility FMediaStreamFileSchemeHandler::GetFileSelectorVisibility(TWeakObjectPtr<UMediaStream> InMediaStreamWeak) const
```

AST · строки 161–169

```
163 Если (FMediaStreamSchemeHandlerLibrary::GetScheme(InMediaStreamWeak) == Scheme)
165   Возвращает EVisibility::Visible
168 Возвращает EVisibility::Collapsed
```

<a id="sym-257433"></a>

## FMediaStreamFileSchemeHandler::OnFilePicked

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.cpp, строка 171 · function

```
void FMediaStreamFileSchemeHandler::OnFilePicked(const FString & InFilePath,TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

Передаёт управление FMediaStreamSchemeHandlerLibrary::SetSource с аргументами InMediaStreamWeak, Scheme, InFilePath. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает FMediaStreamSchemeHandlerLibrary::SetSource(InMediaStreamWeak, Scheme, InFilePath)
```

<a id="sym-257434"></a>

## FMediaStreamFileSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 16 · prototype

```
FMediaStreamSource FMediaStreamFileSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257426)

Комментарий исходника

```
~ Begin IMediaStreamSchemeHandler
```

<a id="sym-257435"></a>

## FMediaStreamFileSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 17 · prototype

```
UMediaPlayer * FMediaStreamFileSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257427)

<a id="sym-257436"></a>

## FMediaStreamFileSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 20 · prototype

```
void FMediaStreamFileSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257430)

<a id="sym-257437"></a>

## FMediaStreamFileSchemeHandler::ResolveFilePath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 25 · prototype

```
FString FMediaStreamFileSchemeHandler::ResolveFilePath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257428)

<a id="sym-257438"></a>

## FMediaStreamFileSchemeHandler::CreateMediaSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 27 · prototype

```
UMediaSource * FMediaStreamFileSchemeHandler::CreateMediaSource(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257429)

<a id="sym-257439"></a>

## FMediaStreamFileSchemeHandler::AddFileSelector

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 30 · prototype

```
void FMediaStreamFileSchemeHandler::AddFileSelector(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257431)

<a id="sym-257440"></a>

## FMediaStreamFileSchemeHandler::GetFileSelectorVisibility

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 32 · prototype

```
EVisibility FMediaStreamFileSchemeHandler::GetFileSelectorVisibility(TWeakObjectPtr<UMediaStream> InMediaStreamWeak) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257432)

<a id="sym-257441"></a>

## FMediaStreamFileSchemeHandler::OnFilePicked

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamFileSchemeHandler.h, строка 34 · prototype

```
void FMediaStreamFileSchemeHandler::OnFilePicked(const FString & InFilePath,TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257433)

<a id="sym-257442"></a>

## FMediaStreamManagedSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamManagedSchemeHandler.cpp, строка 11 · function

```
FMediaStreamSource FMediaStreamManagedSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

AST · строки 11–33

```
13 Объявляет — FMediaStreamSource Source;
15 Если (!IsValid(InOuter))
17   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamManagedSchemeHandler::CreateSource")
18   Возвращает Source
21 Записывает в Source.Scheme значение Scheme
24 Если (false)
26   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Managed Stream in FMediaStreamManagedSchemeHandler::CreateSource [%ls]", *InPath)
27   Возвращает Source
30 Записывает в Source.Path значение InPath
32 Возвращает Source
```

<a id="sym-257443"></a>

## FMediaStreamManagedSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamManagedSchemeHandler.cpp, строка 35 · function

```
UMediaPlayer * FMediaStreamManagedSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–39

```
38 Возвращает nullptr
```

<a id="sym-257444"></a>

## FMediaStreamManagedSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamManagedSchemeHandler.cpp, строка 42 · function

```
void FMediaStreamManagedSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-257445"></a>

## FMediaStreamManagedSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamManagedSchemeHandler.h, строка 13 · prototype

```
FMediaStreamSource FMediaStreamManagedSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257442)

Комментарий исходника

```
~ Begin IMediaStreamSchemeHandler
```

<a id="sym-257446"></a>

## FMediaStreamManagedSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamManagedSchemeHandler.h, строка 14 · prototype

```
UMediaPlayer * FMediaStreamManagedSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257443)

<a id="sym-257447"></a>

## FMediaStreamManagedSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamManagedSchemeHandler.h, строка 17 · prototype

```
void FMediaStreamManagedSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257444)

<a id="sym-257448"></a>

## FMediaStreamSubobjectSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.cpp, строка 13 · function

```
FMediaStreamSource FMediaStreamSubobjectSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

AST · строки 13–36

```
15 Объявляет — FMediaStreamSource Source;
17 Если (!IsValid(InOuter))
19   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamSubobjectSchemeHandler::CreateSource")
20   Возвращает Source
23 Записывает в Source.Scheme значение Scheme
25 Объявляет — UObject* Object = ResolveSubobjectPath(InOuter, InPath);
27 Если (!Object)
29   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Subobject Path in FMediaStreamSubobjectSchemeHandler::CreateSource [%ls]", *InPath)
30   Возвращает Source
33 Записывает в Source.Path значение InPath
35 Возвращает Source
```

<a id="sym-257449"></a>

## FMediaStreamSubobjectSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.cpp, строка 38 · function

```
UMediaPlayer * FMediaStreamSubobjectSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

AST · строки 38–55

```
40 Если (!IsValid(InParams.MediaStream))
42   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Media Stream in FMediaStreamSubobjectSchemeHandler::CreateOrUpdatePlayer")
43   Возвращает nullptr
46 Объявляет — UObject* Subobject = ResolveSubobjectPath(InParams.MediaStream, InParams.MediaStream->GetSource().Path);
48 Если (!IsValid(Subobject))
50   Вызывает UE_LOGF(LogMediaStream, Error, "Invalid Subobject in FMediaStreamSubobjectSchemeHandler::CreateOrUpdatePlayer")
51   Возвращает nullptr
54 Возвращает FMediaStreamObjectHandlerManager::Get().CreateOrUpdatePlayer(InParams << Subobject)
```

<a id="sym-257450"></a>

## FMediaStreamSubobjectSchemeHandler::ResolveSubobjectPath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.cpp, строка 57 · function

```
UObject * FMediaStreamSubobjectSchemeHandler::ResolveSubobjectPath(UObject * InOuter,const FString & InPath)
```

AST · строки 57–61

```
59 Объявляет — const FSoftObjectPath SoftPath = InOuter->GetPathName() + TEXT(".") + InPath;
60 Возвращает SoftPath.ResolveObject()
```

<a id="sym-257451"></a>

## FMediaStreamSubobjectSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.cpp, строка 64 · function

```
void FMediaStreamSubobjectSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

AST · строки 64–67

```
65 Пустое тело функции.
```

<a id="sym-257452"></a>

## FMediaStreamSubobjectSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.h, строка 15 · prototype

```
FMediaStreamSource FMediaStreamSubobjectSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257448)

Комментарий исходника

```
~ Begin IMediaStreamSchemeHandler
```

<a id="sym-257453"></a>

## FMediaStreamSubobjectSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.h, строка 16 · prototype

```
UMediaPlayer * FMediaStreamSubobjectSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257449)

<a id="sym-257454"></a>

## FMediaStreamSubobjectSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.h, строка 19 · prototype

```
void FMediaStreamSubobjectSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257451)

<a id="sym-257455"></a>

## FMediaStreamSubobjectSchemeHandler::ResolveSubobjectPath

Plugins/Experimental/MediaStream/Source/MediaStream/Private/SchemeHandlers/MediaStreamSubobjectSchemeHandler.h, строка 24 · prototype

```
UObject * FMediaStreamSubobjectSchemeHandler::ResolveSubobjectPath(UObject * InOuter,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257450)

<a id="sym-257456"></a>

## IMediaStreamObjectHandler::~IMediaStreamObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamObjectHandler.h, строка 50 · prototype

```
IMediaStreamObjectHandler::~IMediaStreamObjectHandler()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257457"></a>

## IMediaStreamObjectHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamObjectHandler.h, строка 57 · prototype

```
UMediaPlayer * IMediaStreamObjectHandler::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257458"></a>

## IMediaStreamPlayer::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 38 · prototype

```
UMediaStream * IMediaStreamPlayer::GetMediaStream() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257459"></a>

## IMediaStreamPlayer::IsReadOnly

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 42 · prototype

```
bool IMediaStreamPlayer::IsReadOnly() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257460"></a>

## IMediaStreamPlayer::OnCreated

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 45 · prototype

```
void IMediaStreamPlayer::OnCreated()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257461"></a>

## IMediaStreamPlayer::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 50 · prototype

```
void IMediaStreamPlayer::OnSourceChanged(const FMediaStreamSource & InSource)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257462"></a>

## IMediaStreamPlayer::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 56 · prototype

```
UMediaTexture * IMediaStreamPlayer::GetMediaTexture() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257463"></a>

## IMediaStreamPlayer::GetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 62 · prototype

```
const FMediaStreamTextureConfig & IMediaStreamPlayer::GetTextureConfig() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257464"></a>

## IMediaStreamPlayer::SetTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 69 · prototype

```
void IMediaStreamPlayer::SetTextureConfig(const FMediaStreamTextureConfig & InTextureConfig)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257465"></a>

## IMediaStreamPlayer::ApplyTextureConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 76 · prototype

```
void IMediaStreamPlayer::ApplyTextureConfig()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257466"></a>

## IMediaStreamPlayer::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 82 · prototype

```
UMediaPlayer * IMediaStreamPlayer::GetPlayer() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257467"></a>

## IMediaStreamPlayer::HasValidPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 88 · prototype

```
bool IMediaStreamPlayer::HasValidPlayer() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257468"></a>

## IMediaStreamPlayer::GetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 94 · prototype

```
const FMediaStreamPlayerConfig & IMediaStreamPlayer::GetPlayerConfig() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257469"></a>

## IMediaStreamPlayer::SetPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 101 · prototype

```
void IMediaStreamPlayer::SetPlayerConfig(const FMediaStreamPlayerConfig & InPlayerConfig)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257470"></a>

## IMediaStreamPlayer::ApplyPlayerConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 108 · prototype

```
void IMediaStreamPlayer::ApplyPlayerConfig()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257471"></a>

## IMediaStreamPlayer::SetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 116 · prototype

```
bool IMediaStreamPlayer::SetPlaylistIndex(int32 InIndex)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257472"></a>

## IMediaStreamPlayer::GetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 122 · prototype

```
float IMediaStreamPlayer::GetRequestedSeekTime() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257473"></a>

## IMediaStreamPlayer::SetRequestedSeekTime

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 130 · prototype

```
bool IMediaStreamPlayer::SetRequestedSeekTime(float InTime)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257474"></a>

## IMediaStreamPlayer::GetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 136 · prototype

```
int32 IMediaStreamPlayer::GetRequestedSeekFrame() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257475"></a>

## IMediaStreamPlayer::SetRequestedSeekFrame

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 144 · prototype

```
bool IMediaStreamPlayer::SetRequestedSeekFrame(int32 InFrame)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257476"></a>

## IMediaStreamPlayer::GetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 150 · prototype

```
EMediaStreamPlaybackState IMediaStreamPlayer::GetPlaybackState() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257477"></a>

## IMediaStreamPlayer::SetPlaybackState

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 158 · prototype

```
bool IMediaStreamPlayer::SetPlaybackState(EMediaStreamPlaybackState InState)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257478"></a>

## IMediaStreamPlayer::GetPlaylistIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 164 · prototype

```
int32 IMediaStreamPlayer::GetPlaylistIndex() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257479"></a>

## IMediaStreamPlayer::GetPlaylistNum

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 170 · prototype

```
int32 IMediaStreamPlayer::GetPlaylistNum() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257480"></a>

## IMediaStreamPlayer::GetSourceStream

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 176 · prototype

```
UMediaStream * IMediaStreamPlayer::GetSourceStream() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257481"></a>

## IMediaStreamPlayer::OpenSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 183 · prototype

```
bool IMediaStreamPlayer::OpenSource()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257482"></a>

## IMediaStreamPlayer::Play

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 190 · prototype

```
bool IMediaStreamPlayer::Play()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257483"></a>

## IMediaStreamPlayer::Pause

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 197 · prototype

```
bool IMediaStreamPlayer::Pause()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257484"></a>

## IMediaStreamPlayer::Rewind

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 204 · prototype

```
bool IMediaStreamPlayer::Rewind()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257485"></a>

## IMediaStreamPlayer::FastForward

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 211 · prototype

```
bool IMediaStreamPlayer::FastForward()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257486"></a>

## IMediaStreamPlayer::Previous

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 218 · prototype

```
bool IMediaStreamPlayer::Previous()
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257487"></a>

## IMediaStreamPlayer::Next

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 225 · prototype

```
bool IMediaStreamPlayer::Next()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257488"></a>

## IMediaStreamPlayer::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 232 · prototype

```
bool IMediaStreamPlayer::Close()
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257489"></a>

## IMediaStreamPlayer::Deinitialize

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamPlayer.h, строка 237 · prototype

```
void IMediaStreamPlayer::Deinitialize()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257490"></a>

## FMediaStreamSchemeHandlerCreatePlayerParams::operator <<

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 48 · prototype

```
FMediaStreamObjectHandlerCreatePlayerParams FMediaStreamSchemeHandlerCreatePlayerParams::operator <<(UObject * InMediaSource) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257175)

<a id="sym-257491"></a>

## IMediaStreamSchemeHandler::~IMediaStreamSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 58 · prototype

```
IMediaStreamSchemeHandler::~IMediaStreamSchemeHandler()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257492"></a>

## IMediaStreamSchemeHandler::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 66 · prototype

```
FMediaStreamSource IMediaStreamSchemeHandler::CreateSource(UObject * InOuter,const FString & InPath)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257493"></a>

## IMediaStreamSchemeHandler::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 73 · prototype

```
UMediaPlayer * IMediaStreamSchemeHandler::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257494"></a>

## IMediaStreamSchemeHandler::CreatePropertyCustomization

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 90 · prototype

```
void IMediaStreamSchemeHandler::CreatePropertyCustomization(UMediaStream * InMediaStream,IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-257495"></a>

## FMediaStreamSchemeHandlerLibrary::GetStreamSourcePtr

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 98 · prototype

```
FMediaStreamSource * FMediaStreamSchemeHandlerLibrary::GetStreamSourcePtr(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257176)

<a id="sym-257496"></a>

## FMediaStreamSchemeHandlerLibrary::GetScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 100 · prototype

```
FName FMediaStreamSchemeHandlerLibrary::GetScheme(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257177)

<a id="sym-257497"></a>

## FMediaStreamSchemeHandlerLibrary::GetScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 101 · prototype

```
FName FMediaStreamSchemeHandlerLibrary::GetScheme(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257178)

<a id="sym-257498"></a>

## FMediaStreamSchemeHandlerLibrary::GetScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 102 · prototype

```
FName FMediaStreamSchemeHandlerLibrary::GetScheme(TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257179)

<a id="sym-257499"></a>

## FMediaStreamSchemeHandlerLibrary::GetPath

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 104 · prototype

```
FString FMediaStreamSchemeHandlerLibrary::GetPath(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257180)

<a id="sym-257500"></a>

## FMediaStreamSchemeHandlerLibrary::GetPath

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 105 · prototype

```
FString FMediaStreamSchemeHandlerLibrary::GetPath(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257181)

<a id="sym-257501"></a>

## FMediaStreamSchemeHandlerLibrary::GetPath

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 106 · prototype

```
FString FMediaStreamSchemeHandlerLibrary::GetPath(TWeakObjectPtr<UMediaStream> InMediaStreamWeak)
```

[Разбор связанной реализации](symbols-0258.md#sym-257182)

<a id="sym-257502"></a>

## FMediaStreamSchemeHandlerLibrary::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 108 · prototype

```
void FMediaStreamSchemeHandlerLibrary::SetSource(TSharedRef<IPropertyHandle> InPropertyHandle,const FName & InScheme,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257183)

<a id="sym-257503"></a>

## FMediaStreamSchemeHandlerLibrary::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 109 · prototype

```
void FMediaStreamSchemeHandlerLibrary::SetSource(UMediaStream * InMediaStream,const FName & InScheme,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257184)

<a id="sym-257504"></a>

## FMediaStreamSchemeHandlerLibrary::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/IMediaStreamSchemeHandler.h, строка 110 · prototype

```
void FMediaStreamSchemeHandlerLibrary::SetSource(TWeakObjectPtr<UMediaStream> InMediaStreamWeak,const FName & InScheme,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257185)

<a id="sym-257505"></a>

## UMediaStream::GetSourcePropertyName

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 26 · prototype

```
FName UMediaStream::GetSourcePropertyName()
```

[Разбор связанной реализации](symbols-0258.md#sym-257109)

<a id="sym-257506"></a>

## UMediaStream::GetPlayerPropertyName

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 27 · prototype

```
FName UMediaStream::GetPlayerPropertyName()
```

[Разбор связанной реализации](symbols-0258.md#sym-257110)

<a id="sym-257507"></a>

## UMediaStream::~UMediaStream

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 29 · prototype

```
UMediaStream::~UMediaStream()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257508"></a>

## UMediaStream::HasValidSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 35 · prototype

```
bool UMediaStream::HasValidSource() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257111)

Комментарий исходника

```
@return True if the media source scheme is not empty. Does not guarantee the source is correct, only valid.
```

<a id="sym-257509"></a>

## UMediaStream::GetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 41 · prototype

```
const FMediaStreamSource & UMediaStream::GetSource() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257112)

Комментарий исходника

```
@return The current Media Stream Source. Does not guaranteed that it is valid.
```

<a id="sym-257510"></a>

## UMediaStream::ResolveSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 48 · prototype

```
const FMediaStreamSource & UMediaStream::ResolveSource() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257113)

Комментарий исходника

```
@return The source at the end of the chain of proxy players, or the local one if it is local. If
the chain is interrupted, the last link in the chain's source will be returned.
```

<a id="sym-257511"></a>

## UMediaStream::SetSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 56 · prototype

```
bool UMediaStream::SetSource(const FMediaStreamSource & InSource)
```

[Разбор связанной реализации](symbols-0258.md#sym-257114)

Комментарий исходника

```
Sets a new Media Stream Source and inits the Player. It should be ready to use if this returns true.
@param InSource The new source.
@return True if the source was successfully applied.
```

<a id="sym-257512"></a>

## UMediaStream::GetPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 62 · prototype

```
TScriptInterface<IMediaStreamPlayer> UMediaStream::GetPlayer() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257115)

Комментарий исходника

```
@return Gets the active Media Stream Player.
```

<a id="sym-257513"></a>

## UMediaStream::EnsurePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 70 · prototype

```
bool UMediaStream::EnsurePlayer(bool bInForceRecreatePlayer=false)
```

[Разбор связанной реализации](symbols-0258.md#sym-257116)

Комментарий исходника

```
Creates a player if it doesn't exist.
@param  bInForceRecreatePlayer Will remove and recreate the player.
@return True if a valid player exists.
```

<a id="sym-257514"></a>

## UMediaStream::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 75 · prototype

```
UMediaStream::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSourceChanged,UMediaStream *,InMediaStream)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourceChanged,UMediaStream *,InMediaStream). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-257515"></a>

## UMediaStream::GetOnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 76 · prototype

```
FOnSourceChanged & UMediaStream::GetOnSourceChanged()
```

[Разбор связанной реализации](symbols-0258.md#sym-257117)

<a id="sym-257516"></a>

## UMediaStream::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 81 · prototype

```
UMediaStream::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPlayerChanged,UMediaStream *,InMediaStream)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerChanged,UMediaStream *,InMediaStream). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-257517"></a>

## UMediaStream::GetOnPlayerChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 82 · prototype

```
FOnPlayerChanged & UMediaStream::GetOnPlayerChanged()
```

[Разбор связанной реализации](symbols-0258.md#sym-257118)

<a id="sym-257518"></a>

## UMediaStream::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 89 · prototype

```
UMediaStream::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreSourceChange,UMediaStream *)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreSourceChange,UMediaStream *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-257519"></a>

## UMediaStream::GetOnPreSourceChange

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 90 · prototype

```
FOnPreSourceChange & UMediaStream::GetOnPreSourceChange()
```

[Разбор связанной реализации](symbols-0258.md#sym-257119)

<a id="sym-257520"></a>

## UMediaStream::Close

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 95 · prototype

```
void UMediaStream::Close()
```

[Разбор связанной реализации](symbols-0258.md#sym-257120)

Комментарий исходника

```
Stops the media stream and unloads any resources.
```

<a id="sym-257521"></a>

## UMediaStream::PreEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 99 · prototype

```
void UMediaStream::PreEditUndo()
```

[Разбор связанной реализации](symbols-0258.md#sym-257121)

<a id="sym-257522"></a>

## UMediaStream::PostEditUndo

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 100 · prototype

```
void UMediaStream::PostEditUndo()
```

[Разбор связанной реализации](symbols-0258.md#sym-257122)

<a id="sym-257523"></a>

## UMediaStream::PostEditChangeProperty

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 101 · prototype

```
void UMediaStream::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0258.md#sym-257123)

<a id="sym-257524"></a>

## UMediaStream::PostDuplicate

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 103 · prototype

```
void UMediaStream::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0258.md#sym-257124)

<a id="sym-257525"></a>

## UMediaStream::PostEditImport

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 104 · prototype

```
void UMediaStream::PostEditImport()
```

[Разбор связанной реализации](symbols-0258.md#sym-257125)

<a id="sym-257526"></a>

## UMediaStream::PostNetReceive

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 105 · prototype

```
void UMediaStream::PostNetReceive()
```

[Разбор связанной реализации](symbols-0258.md#sym-257126)

<a id="sym-257527"></a>

## UMediaStream::BeginDestroy

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 106 · prototype

```
void UMediaStream::BeginDestroy()
```

[Разбор связанной реализации](symbols-0258.md#sym-257127)

<a id="sym-257528"></a>

## UMediaStream::GetProxyRate

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 110 · prototype

```
float UMediaStream::GetProxyRate() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257128)

Комментарий исходника

```
~ Begin IMediaPlayerProxyInterface
```

<a id="sym-257529"></a>

## UMediaStream::SetProxyRate

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 111 · prototype

```
bool UMediaStream::SetProxyRate(float Rate)
```

[Разбор связанной реализации](symbols-0258.md#sym-257129)

<a id="sym-257530"></a>

## UMediaStream::IsExternalControlAllowed

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 112 · prototype

```
bool UMediaStream::IsExternalControlAllowed()
```

[Разбор связанной реализации](symbols-0258.md#sym-257130)

<a id="sym-257531"></a>

## UMediaStream::GetCacheSettings

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 113 · prototype

```
const FMediaSourceCacheSettings & UMediaStream::GetCacheSettings() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257131)

<a id="sym-257532"></a>

## UMediaStream::ProxyGetMediaSourceFromIndex

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 114 · prototype

```
UMediaSource * UMediaStream::ProxyGetMediaSourceFromIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257132)

<a id="sym-257533"></a>

## UMediaStream::ProxyGetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 115 · prototype

```
UMediaTexture * UMediaStream::ProxyGetMediaTexture(int32 LayerIndex,int32 TextureIndex)
```

[Разбор связанной реализации](symbols-0258.md#sym-257133)

<a id="sym-257534"></a>

## UMediaStream::ProxyReleaseMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 116 · prototype

```
void UMediaStream::ProxyReleaseMediaTexture(int32 LayerIndex,int32 TextureIndex)
```

[Разбор связанной реализации](symbols-0258.md#sym-257134)

<a id="sym-257535"></a>

## UMediaStream::ProxySetAspectRatio

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 117 · prototype

```
bool UMediaStream::ProxySetAspectRatio(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0258.md#sym-257135)

<a id="sym-257536"></a>

## UMediaStream::ProxySetTextureBlend

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 118 · prototype

```
void UMediaStream::ProxySetTextureBlend(int32 LayerIndex,int32 TextureIndex,float Blend)
```

[Разбор связанной реализации](symbols-0258.md#sym-257136)

<a id="sym-257537"></a>

## UMediaStream::ApplySource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStream.h, строка 150 · prototype

```
bool UMediaStream::ApplySource()
```

[Разбор связанной реализации](symbols-0258.md#sym-257137)

Комментарий исходника

```
Applies the current source settings to this Media Stream, potentially changing the Media Stream Player.
@return True if it was successful.
```

<a id="sym-257538"></a>

## AMediaStreamActor::AMediaStreamActor

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamActor.h, строка 18 · prototype

```
AMediaStreamActor::AMediaStreamActor()
```

[Разбор связанной реализации](symbols-0258.md#sym-257138)

<a id="sym-257539"></a>

## UMediaStreamComponent::UMediaStreamComponent

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamComponent.h, строка 19 · prototype

```
UMediaStreamComponent::UMediaStreamComponent()
```

[Разбор связанной реализации](symbols-0258.md#sym-257142)

<a id="sym-257540"></a>

## UMediaStreamComponent::PostInitProperties

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamComponent.h, строка 22 · prototype

```
void UMediaStreamComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0258.md#sym-257143)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-257541"></a>

## UMediaStreamComponent::PostLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamComponent.h, строка 23 · prototype

```
void UMediaStreamComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0258.md#sym-257144)

<a id="sym-257542"></a>

## UMediaStreamComponent::PostNetReceive

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamComponent.h, строка 24 · prototype

```
void UMediaStreamComponent::PostNetReceive()
```

[Разбор связанной реализации](symbols-0258.md#sym-257145)

<a id="sym-257543"></a>

## UMediaStreamComponent::OnSourceChanged

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamComponent.h, строка 35 · prototype

```
void UMediaStreamComponent::OnSourceChanged(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257146)

<a id="sym-257544"></a>

## UMediaStreamComponent::InitPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamComponent.h, строка 37 · prototype

```
void UMediaStreamComponent::InitPlayer()
```

[Разбор связанной реализации](symbols-0258.md#sym-257147)

<a id="sym-257545"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaStream,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-257546"></a>

## FMediaStreamModule::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 24 · prototype

```
FMediaStreamModule & FMediaStreamModule::Get()
```

[Разбор связанной реализации](symbols-0258.md#sym-257149)

<a id="sym-257547"></a>

## FMediaStreamModule::CanOpenSourceOnLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 26 · prototype

```
bool FMediaStreamModule::CanOpenSourceOnLoad()
```

[Разбор связанной реализации](symbols-0258.md#sym-257150)

<a id="sym-257548"></a>

## FMediaStreamModule::CanAutoplay

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 28 · prototype

```
bool FMediaStreamModule::CanAutoplay() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257151)

<a id="sym-257549"></a>

## FMediaStreamModule::StartupModule

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 31 · prototype

```
void FMediaStreamModule::StartupModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257152)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-257550"></a>

## FMediaStreamModule::ShutdownModule

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 32 · prototype

```
void FMediaStreamModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257153)

<a id="sym-257551"></a>

## FMediaStreamModule::OnMapLoad

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 39 · prototype

```
void FMediaStreamModule::OnMapLoad(const FString & InFilename,FCanLoadMap & OutCanLoadMap)
```

[Разбор связанной реализации](symbols-0258.md#sym-257154)

<a id="sym-257552"></a>

## FMediaStreamModule::OnMapOpened

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamModule.h, строка 41 · prototype

```
void FMediaStreamModule::OnMapOpened(const FString & InFilename,bool bInTemplate)
```

[Разбор связанной реализации](symbols-0258.md#sym-257155)

<a id="sym-257553"></a>

## FMediaStreamObjectHandlerManager::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 28 · prototype

```
FMediaStreamObjectHandlerManager & FMediaStreamObjectHandlerManager::Get()
```

[Разбор связанной реализации](symbols-0258.md#sym-257157)

Комментарий исходника

```
@return Gets the instance of this manager.
```

<a id="sym-257554"></a>

## FMediaStreamObjectHandlerManager::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 35 · prototype

```
bool FMediaStreamObjectHandlerManager::CanHandleObject(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257158)

Комментарий исходника

```
Checks whether the given class has a class handler. Checks each super class too.
@param InClass The class to check.
@return True if any handler can handle the class.
```

<a id="sym-257555"></a>

## FMediaStreamObjectHandlerManager::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 44 · function

```
bool FMediaStreamObjectHandlerManager::CanHandleObject() const
```

AST · строки 44–47

```
46 Возвращает CanHandleObject(InClassName::StaticClass())
```

<a id="sym-257556"></a>

## FMediaStreamObjectHandlerManager::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 54 · prototype

```
bool FMediaStreamObjectHandlerManager::CanHandleObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257159)

Комментарий исходника

```
Checks whether the given object's class has a class handler. Checks each super class too.
@param InObject The object whose class is to be checked.
@return True if any handler can handle the object's class.
```

<a id="sym-257557"></a>

## FMediaStreamObjectHandlerManager::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 61 · prototype

```
bool FMediaStreamObjectHandlerManager::HasObjectHandler(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257161)

Комментарий исходника

```
Checks whether a class has a handler registered.
@param InClass The class to check. Must be an exact match.
@return True if the handler is registered.
```

<a id="sym-257558"></a>

## FMediaStreamObjectHandlerManager::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 68 · prototype

```
bool FMediaStreamObjectHandlerManager::HasObjectHandler(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257162)

Комментарий исходника

```
Checks whether an object's class has a handler registered.
@param InObject The object whose class to check. Must be an exact match.
@return True if the handler is registered.
```

<a id="sym-257559"></a>

## FMediaStreamObjectHandlerManager::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 77 · function

```
bool FMediaStreamObjectHandlerManager::HasObjectHandler() const
```

AST · строки 77–80

```
79 Возвращает HasObjectHandler(InClassName::StaticClass())
```

<a id="sym-257560"></a>

## FMediaStreamObjectHandlerManager::GetHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 87 · prototype

```
TSharedPtr<IMediaStreamObjectHandler> FMediaStreamObjectHandlerManager::GetHandler(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257163)

Комментарий исходника

```
Does an hierarchical search for a handler that can handle the given class.
@param InClass A validity checked UObject class.
@return The handler for the class, if found.
```

<a id="sym-257561"></a>

## FMediaStreamObjectHandlerManager::RegisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 96 · prototype

```
bool FMediaStreamObjectHandlerManager::RegisterObjectHandler(const UClass * InClass,const TSharedRef<IMediaStreamObjectHandler> & InHandler)
```

[Разбор связанной реализации](symbols-0258.md#sym-257164)

Комментарий исходника

```
Registers a Object handler that creates a media player for the given object class. Holds a strong reference.
Does not replace an already registered handler.
@param InClass The class of the object handled.
@param InHandler The handle which creates the media player.
@return True if the handler was registered.
```

<a id="sym-257562"></a>

## FMediaStreamObjectHandlerManager::RegisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 106 · function

```
bool FMediaStreamObjectHandlerManager::RegisterObjectHandler(const TSharedRef<IMediaStreamObjectHandler> & InHandler)
```

AST · строки 106–109

```
108 Возвращает RegisterObjectHandler(InClassName::StaticClass(), InHandler)
```

<a id="sym-257563"></a>

## FMediaStreamObjectHandlerManager::RegisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 121 · function

```
bool FMediaStreamObjectHandlerManager::RegisterObjectHandler(const UClass * InClass,InArgsType &&...InArgs)
```

AST · строки 121–124

```
123 Возвращает RegisterObjectHandler(InClass, MakeShared<InHandlerClass>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-257564"></a>

## FMediaStreamObjectHandlerManager::RegisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 137 · function

```
bool FMediaStreamObjectHandlerManager::RegisterObjectHandler(InArgsType &&...InArgs)
```

AST · строки 137–140

```
139 Возвращает RegisterObjectHandler(InClassName::StaticClass(), MakeShared<InHandlerClass>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-257565"></a>

## FMediaStreamObjectHandlerManager::RegisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 151 · function

```
bool FMediaStreamObjectHandlerManager::RegisterObjectHandler(InArgsType &&...InArgs)
```

AST · строки 151–154

```
153 Возвращает RegisterObjectHandler(InHandlerClass::GetClass(), MakeShared<InHandlerClass>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-257566"></a>

## FMediaStreamObjectHandlerManager::UnregisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 161 · prototype

```
TSharedPtr<IMediaStreamObjectHandler> FMediaStreamObjectHandlerManager::UnregisterObjectHandler(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0258.md#sym-257165)

Комментарий исходника

```
Unregisters a Object handler.
@param InClass The class to unregister.
@return The removed Object handler, if found.
```

<a id="sym-257567"></a>

## FMediaStreamObjectHandlerManager::UnregisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 170 · function

```
TSharedPtr<IMediaStreamObjectHandler> FMediaStreamObjectHandlerManager::UnregisterObjectHandler()
```

AST · строки 170–173

```
172 Возвращает RegisterObjectHandler(InClassName::StaticClass())
```

<a id="sym-257568"></a>

## FMediaStreamObjectHandlerManager::UnregisterObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 182 · function

```
TSharedPtr<InHandlerClass> FMediaStreamObjectHandlerManager::UnregisterObjectHandler()
```

AST · строки 182–185

```
184 Возвращает StaticCastSharedPtr<InHandlerClass>(UnregisterObjectHandler(InHandlerClass::GetClass()))
```

<a id="sym-257569"></a>

## FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerManager.h, строка 192 · prototype

```
UMediaPlayer * FMediaStreamObjectHandlerManager::CreateOrUpdatePlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257160)

Комментарий исходника

```
Create or update a UMediaPlayer for the provided source.
Note: This usually means loading the media source. @see bCanLoadSource.
@return A player or nullptr.
```

<a id="sym-257570"></a>

## UMediaStreamObjectHandlerSubsystem::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerSubsystem.h, строка 26 · prototype

```
UMediaStreamObjectHandlerSubsystem * UMediaStreamObjectHandlerSubsystem::Get()
```

[Разбор связанной реализации](symbols-0258.md#sym-257166)

Комментарий исходника

```
@return Gets the instance of this subsystem.
```

<a id="sym-257571"></a>

## UMediaStreamObjectHandlerSubsystem::CanHandleObject

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerSubsystem.h, строка 34 · prototype

```
bool UMediaStreamObjectHandlerSubsystem::CanHandleObject(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257167)

Комментарий исходника

```
Checks whether the given class has a class handler. Checks each super class too.
@param InClass The class to check.
@return True if any handler can handle the class.
```

<a id="sym-257572"></a>

## UMediaStreamObjectHandlerSubsystem::HasObjectHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerSubsystem.h, строка 42 · prototype

```
bool UMediaStreamObjectHandlerSubsystem::HasObjectHandler(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257169)

Комментарий исходника

```
Checks whether a class has a handler registered.
@param InClass The class to check. Must be an exact match.
@return True if the handler is registered.
```

<a id="sym-257573"></a>

## UMediaStreamObjectHandlerSubsystem::CreateMediaPlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamObjectHandlerSubsystem.h, строка 50 · prototype

```
UMediaPlayer * UMediaStreamObjectHandlerSubsystem::CreateMediaPlayer(const FMediaStreamObjectHandlerCreatePlayerParams & InParams) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257168)

Комментарий исходника

```
Create or update a UMediaPlayer for the provided source.
Note: This usually means loading the media source. @see bCanLoadSource.
@return A player or nullptr.
```

<a id="sym-257574"></a>

## FMediaStreamPlayerConfig::operator ==

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamPlayerConfig.h, строка 60 · prototype

```
bool FMediaStreamPlayerConfig::operator ==(const FMediaStreamPlayerConfig & InOther) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257170)

<a id="sym-257575"></a>

## FMediaStreamPlayerConfig::CreateOptions

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamPlayerConfig.h, строка 62 · prototype

```
FMediaPlayerOptions FMediaStreamPlayerConfig::CreateOptions(const FTimespan & InStartTime,const TMap<FName,FVariant> & InCustomOptions={}) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257171)

<a id="sym-257576"></a>

## FMediaStreamPlayerConfig::ApplyConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamPlayerConfig.h, строка 64 · prototype

```
void FMediaStreamPlayerConfig::ApplyConfig(UMediaPlayer & InMediaPlayer) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257172)

<a id="sym-257577"></a>

## FMediaStreamPlayerConfig::ApplyRate

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamPlayerConfig.h, строка 66 · prototype

```
bool FMediaStreamPlayerConfig::ApplyRate(UMediaPlayer & InMediaPlayer) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257174)

<a id="sym-257578"></a>

## FMediaStreamSchemeHandlerManager::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 25 · prototype

```
FMediaStreamSchemeHandlerManager & FMediaStreamSchemeHandlerManager::Get()
```

[Разбор связанной реализации](symbols-0258.md#sym-257186)

Комментарий исходника

```
@return Gets the instance of this manager.
```

<a id="sym-257579"></a>

## FMediaStreamSchemeHandlerManager::HasSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 32 · prototype

```
bool FMediaStreamSchemeHandlerManager::HasSchemeHandler(FName InScheme) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257187)

Комментарий исходника

```
Checks whether a scheme has a handler registered.
@param InScheme The scheme to check.
@return True if the handler is registered.
```

<a id="sym-257580"></a>

## FMediaStreamSchemeHandlerManager::GetSchemeHandlerNames

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 37 · prototype

```
TArray<FName> FMediaStreamSchemeHandlerManager::GetSchemeHandlerNames() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257188)

Комментарий исходника

```
@return Gets the list of registered scheme handlers.
```

<a id="sym-257581"></a>

## FMediaStreamSchemeHandlerManager::RegisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 46 · prototype

```
bool FMediaStreamSchemeHandlerManager::RegisterSchemeHandler(FName InScheme,const TSharedRef<IMediaStreamSchemeHandler> & InHandler)
```

[Разбор связанной реализации](symbols-0258.md#sym-257189)

Комментарий исходника

```
Registers a Scheme handler. Holds a strong reference.
Does not replace an already registered handler.
@param InScheme The scheme name.
@param InHandler The handler which converts the path to a stream source.
@return True if the handler was registered.
```

<a id="sym-257582"></a>

## FMediaStreamSchemeHandlerManager::RegisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 58 · function

```
bool FMediaStreamSchemeHandlerManager::RegisterSchemeHandler(FName InScheme,InArgsType &&...InArgs)
```

AST · строки 58–61

```
60 Возвращает RegisterSchemeHandler(InScheme, MakeShared<InHandlerClass>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-257583"></a>

## FMediaStreamSchemeHandlerManager::RegisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 72 · function

```
bool FMediaStreamSchemeHandlerManager::RegisterSchemeHandler(InArgsType &&...InArgs)
```

AST · строки 72–75

```
74 Возвращает RegisterSchemeHandler(InHandlerClass::Scheme, MakeShared<InHandlerClass>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-257584"></a>

## FMediaStreamSchemeHandlerManager::UnregisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 82 · prototype

```
TSharedPtr<IMediaStreamSchemeHandler> FMediaStreamSchemeHandlerManager::UnregisterSchemeHandler(FName InScheme)
```

[Разбор связанной реализации](symbols-0258.md#sym-257190)

Комментарий исходника

```
Unregisters a Scheme handler.
@param InScheme The scheme to unregister.
@return The removed Scheme handler, if found.
```

<a id="sym-257585"></a>

## FMediaStreamSchemeHandlerManager::UnregisterSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 91 · function

```
TSharedPtr<IMediaStreamSchemeHandler> FMediaStreamSchemeHandlerManager::UnregisterSchemeHandler()
```

Возвращает результат UnregisterSchemeHandler с аргументами InHandlerClass::Scheme. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает UnregisterSchemeHandler(InHandlerClass::Scheme)
```

<a id="sym-257586"></a>

## FMediaStreamSchemeHandlerManager::GetHandlerTypeForScheme

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 101 · prototype

```
TSharedPtr<IMediaStreamSchemeHandler> FMediaStreamSchemeHandlerManager::GetHandlerTypeForScheme(FName InScheme) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257191)

Комментарий исходника

```
Finds the handler which is used for the given scheme.
@param InScheme The scheme to check.
@return The found handler or nullptr.
```

<a id="sym-257587"></a>

## FMediaStreamSchemeHandlerManager::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 110 · prototype

```
FMediaStreamSource FMediaStreamSchemeHandlerManager::CreateSource(UObject * InOuter,FName InScheme,const FString & InPath) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257193)

Комментарий исходника

```
Create a Media Stream Source from a scheme and path. Must have a registered handler.
@param InOuter The container of the source.
@param InScheme The scheme used to resolve the path.
@param InPath The path to the media source. This should not be Url encoded.
@return A valid stream source object or none if it was not a valid Url.
```

<a id="sym-257588"></a>

## FMediaStreamSchemeHandlerManager::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerManager.h, строка 117 · prototype

```
UMediaPlayer * FMediaStreamSchemeHandlerManager::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257192)

Комментарий исходника

```
Create or update a UMediaPlayer for the provided source.
Note: This usually means loading the media source. @see bCanLoadSource.
@return A player or nullptr.
```

<a id="sym-257589"></a>

## UMediaStreamSchemeHandlerSubsystem::Get

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerSubsystem.h, строка 30 · prototype

```
UMediaStreamSchemeHandlerSubsystem * UMediaStreamSchemeHandlerSubsystem::Get()
```

[Разбор связанной реализации](symbols-0258.md#sym-257194)

Комментарий исходника

```
@return Gets the instance of this subsystem.
```

<a id="sym-257590"></a>

## UMediaStreamSchemeHandlerSubsystem::HasSchemeHandler

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerSubsystem.h, строка 38 · prototype

```
bool UMediaStreamSchemeHandlerSubsystem::HasSchemeHandler(FName InScheme) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257195)

Комментарий исходника

```
Checks whether a scheme has a handler registered.
@param InScheme The scheme to check.
@return True if the handler is registered.
```

<a id="sym-257591"></a>

## UMediaStreamSchemeHandlerSubsystem::GetSchemeHandlerNames

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerSubsystem.h, строка 44 · prototype

```
TArray<FName> UMediaStreamSchemeHandlerSubsystem::GetSchemeHandlerNames() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257196)

Комментарий исходника

```
@return Gets the list of registered scheme handlers.
```

<a id="sym-257592"></a>

## UMediaStreamSchemeHandlerSubsystem::CreateSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerSubsystem.h, строка 54 · prototype

```
FMediaStreamSource UMediaStreamSchemeHandlerSubsystem::CreateSource(UObject * InOuter,FName InScheme,const FString & InPath) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257198)

Комментарий исходника

```
Create a Media Stream Source from a scheme and path. Must have a registered handler.
@param InOuter The container of the source.
@param InScheme The scheme used to resolve the path.
@param InPath The path to the media source. This should not be Url encoded.
@return A valid stream source object or none if it was not a valid Url.
```

<a id="sym-257593"></a>

## UMediaStreamSchemeHandlerSubsystem::CreateOrUpdatePlayer

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSchemeHandlerSubsystem.h, строка 62 · prototype

```
UMediaPlayer * UMediaStreamSchemeHandlerSubsystem::CreateOrUpdatePlayer(const FMediaStreamSchemeHandlerCreatePlayerParams & InParams) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257197)

Комментарий исходника

```
Create or update a UMediaPlayer for the provided source.
Note: This usually means loading the media source. @see bCanLoadSource.
@return A player or nullptr.
```

<a id="sym-257594"></a>

## FMediaStreamSource::operator ==

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSource.h, строка 50 · prototype

```
bool FMediaStreamSource::operator ==(const FMediaStreamSource & InOther) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257199)

<a id="sym-257595"></a>

## UMediaStreamSourceBlueprintFunctionLibrary::GetSchemeTypes

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSource.h, строка 60 · prototype

```
TArray<FName> UMediaStreamSourceBlueprintFunctionLibrary::GetSchemeTypes()
```

[Разбор связанной реализации](symbols-0258.md#sym-257200)

<a id="sym-257596"></a>

## UMediaStreamSourceBlueprintLibrary::IsValidMediaSource

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 30 · prototype

```
bool UMediaStreamSourceBlueprintLibrary::IsValidMediaSource(const FMediaStreamSource & InSource)
```

[Разбор связанной реализации](symbols-0258.md#sym-257201)

Комментарий исходника

```
Checks the media stream to see if its source type is none or set to something valid.
And that the path is not empty.
@param InSource The source to check.
@return True if the source is valid. Does not guarantee it is correct, only valid.
```

<a id="sym-257597"></a>

## UMediaStreamSourceBlueprintLibrary::IsAssetValid

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 38 · prototype

```
bool UMediaStreamSourceBlueprintLibrary::IsAssetValid(const TSoftObjectPtr<UObject> & InAsset)
```

[Разбор связанной реализации](symbols-0258.md#sym-257202)

Комментарий исходника

```
Checks the Asset pointer to see if it's a valid asset for a Media Stream Source.
@param InAsset The asset to check.
@return True if the asset is valid.
```

<a id="sym-257598"></a>

## UMediaStreamSourceBlueprintLibrary::IsAssetPathValid

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 46 · prototype

```
bool UMediaStreamSourceBlueprintLibrary::IsAssetPathValid(const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257203)

Комментарий исходника

```
Checks the Asset path to see if it's a valid asset for a Media Stream Source.
@param InPath The asset path to check.
@return True if the asset is valid.
```

<a id="sym-257599"></a>

## UMediaStreamSourceBlueprintLibrary::IsAssetSoftPathValid

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 54 · prototype

```
bool UMediaStreamSourceBlueprintLibrary::IsAssetSoftPathValid(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257204)

Комментарий исходника

```
Checks the Asset soft path to see if it's a valid asset for a Media Stream Source.
@param InPath The asset soft path to check.
@return True if the asset is valid.
```

<a id="sym-257600"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 64 · prototype

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSchemePath(UMediaStream * InMediaStream,FName InScheme,const FString & InPath)
```

[Разбор связанной реализации](symbols-0258.md#sym-257205)

Комментарий исходника

```
Create a Media Stream Source from an Asset. Must have a registered handler.
@param InMediaStream The owning Media Stream
@param InScheme The scheme of the source.
@param InPath The path to the source.
@return A valid stream source object or none if it was not a valid object.
```

<a id="sym-257601"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 73 · prototype

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset(UMediaStream * InMediaStream,const TSoftObjectPtr<UObject> & InAsset)
```

[Разбор связанной реализации](symbols-0258.md#sym-257206)

Комментарий исходника

```
Create a Media Stream Source from an Asset. Must have a registered handler.
@param InMediaStream The owning Media Stream
@param InObject The playable object.
@return A valid stream source object or none if it was not a valid object.
```

<a id="sym-257602"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromStreamName

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 82 · prototype

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromStreamName(UMediaStream * InMediaStream,FName InStreamName)
```

[Разбор связанной реализации](symbols-0258.md#sym-257207)

Комментарий исходника

```
Create a Media Stream Source from a stream name. Must be set up via the Media Source Manager.
@param InMediaStream The owning Media Stream
@param InStreamName The name of the registered stream.
@return A valid stream source object or none if it was not a valid stream or the stream was not found.
```

<a id="sym-257603"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromFile

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 91 · prototype

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromFile(UMediaStream * InMediaStream,const FString & InFileName)
```

[Разбор связанной реализации](symbols-0258.md#sym-257208)

Комментарий исходника

```
Create a Media Stream Source from a file name.
@param InMediaStream The owning Media Stream
@param InFileName The path to the file name. Should be a full path or relative to the project or engine root.
@return A valid stream source object or none if the file was not found.
```

<a id="sym-257604"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobject

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 101 · prototype

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobject(UMediaStream * InMediaStream,UObject * InObject)
```

[Разбор связанной реализации](symbols-0258.md#sym-257209)

Комментарий исходника

```
Create a Media Stream Source from an object.
@param InMediaStream The owning Media Stream
@param InRootObject Root of the relative path.
@param InObject The playable object. Should share a common ancestor with the Media Stream, but this is not enforced.
@return A valid stream source object or none if the file was not found.
```

<a id="sym-257605"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobjectClass

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 111 · prototype

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobjectClass(UMediaStream * InMediaStream,const UClass * InClass)
```

[Разбор связанной реализации](symbols-0258.md#sym-257210)

Комментарий исходника

```
Create a Media Stream Source by instantiating the given class.
@param InMediaStream The owning Media Stream
@param InClass The class of a playable object.
@param InOuter The outer of the new object. Defaults to the media stream object.
@return A valid stream source object or none if the file was not found.
```

<a id="sym-257606"></a>

## UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobject

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamSourceBlueprintLibrary.h, строка 122 · function

```
FMediaStreamSource UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromSubobject(UMediaStream * InMediaStream)
```

AST · строки 122–125

```
124 Возвращает MakeMediaSourceFromSubobjectClass(InMediaStream, InClassName::StaticClass())
```

<a id="sym-257607"></a>

## FMediaStreamTextureConfig::operator ==

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamTextureConfig.h, строка 19 · prototype

```
bool FMediaStreamTextureConfig::operator ==(const FMediaStreamTextureConfig & InOther) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257211)

<a id="sym-257608"></a>

## FMediaStreamTextureConfig::ApplyConfig

Plugins/Experimental/MediaStream/Source/MediaStream/Public/MediaStreamTextureConfig.h, строка 21 · prototype

```
void FMediaStreamTextureConfig::ApplyConfig(UMediaTexture & InMediaTexture) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257212)

<a id="sym-257609"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::CustomizeDetails

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 20 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 20–70

```
23 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
24 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
25 Вызывает MediaStreamsList.Reserve(Objects.Num())
27 Перебор — for (TWeakObjectPtr<UObject>& Obj : Objects)
29   Объявляет — TWeakObjectPtr<UMediaStream> MediaStream = Cast<UMediaStream>(Obj.Get());
30   Если (MediaStream.IsValid())
32     Вызывает MediaStreamsList.Add(MediaStream)
36 Если (MediaStreamsList.IsEmpty())
38   Завершает вызов без значения
41 Объявляет — bool bHasValidPlayer = false;
43 Если (TSharedPtr<IPropertyHandle> PlayerHandle = InDetailBuilder.GetProperty(UMediaStream::GetPlayerPropertyName()))
45   Объявляет — UObject* Player;
47   Если (PlayerHandle->GetValue(Player) != FPropertyAccess::Result::Fail)
49     Если (Player)
51       Записывает в bHasValidPlayer значение true
56 Если (bHasValidPlayer)
58   Вызывает AddControlCategory(InDetailBuilder)
61 Вызывает AddSourceCategory(InDetailBuilder)
63 Если (bHasValidPlayer)
65   Вызывает AddDetailsCategory(InDetailBuilder)
66   Вызывает AddTextureCategory(InDetailBuilder)
67   Вызывает AddCacheCategory(InDetailBuilder)
68   Вызывает AddPlayerCategory(InDetailBuilder)
```

<a id="sym-257610"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddControlCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 72 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddControlCategory(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 72–122

```
74 Объявляет — UMediaStream* MediaStream = GetMediaStream();
76 Если (!MediaStream)
78   Завершает вызов без значения
81 Объявляет — IDetailCategoryBuilder& ControlsCategory = InDetailBuilder.EditCategory("Media Controls");
84 Операция — ControlsCategory.AddCustomRow(LOCTEXT("Track", "Track")) .IsEnabled(TAttribute<bool>::CreateSPLambda(this, [this]() { if (UMediaStream* MediaStream = GetMediaStream()) { return !FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream); } return false; })) [ FMediaStreamWidgets::CreateTrackWidget({MediaStream}) ]
100 Операция — ControlsCategory.AddCustomRow(LOCTEXT("Controls", "Controls")) [ FMediaStreamWidgets::CreateControlsWidget({MediaStream}) ]
105 Объявляет — TSharedPtr<IPropertyHandle> PlayerHandle = InDetailBuilder.GetProperty(UMediaStream::GetPlayerPropertyName());
106 Объявляет — TSharedPtr<IPropertyHandle> PlayerConfigHandle = PlayerHandle->GetChildHandle("PlayerConfig");
108 Если (!PlayerConfigHandle.IsValid())
110   Завершает вызов без значения
113 Если (TSharedPtr<IPropertyHandle> PlayerOnOpenHandle = PlayerHandle->GetChildHandle("bPlayOnOpen"))
115   Вызывает ControlsCategory.AddProperty(PlayerOnOpenHandle)
118 Если (TSharedPtr<IPropertyHandle> LoopingHandle = PlayerHandle->GetChildHandle("bLooping"))
120   Вызывает ControlsCategory.AddProperty(LoopingHandle)
```

<a id="sym-257611"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddControlCategory::__anon936a44950102

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 87 · function

```
UE::MediaStreamEditor::FMediaStreamCustomization::AddControlCategory::__anon936a44950102()
```

Лямбда AST · строки 87–94

```
86 Захват лямбды — [this]
88 Если (UMediaStream* MediaStream = GetMediaStream())
90   Возвращает !FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream)
93 Возвращает false
```

<a id="sym-257612"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddSourceCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 124 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddSourceCategory(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 124–184

```
126 Объявляет — TSharedPtr<IPropertyHandle> SourceHandle = InDetailBuilder.GetProperty(UMediaStream::GetSourcePropertyName());
128 Если (!SourceHandle.IsValid())
130   Завершает вызов без значения
133 Вызывает SourceHandle->MarkHiddenByCustomization()
135 Объявляет — IDetailCategoryBuilder& SourceCategory = InDetailBuilder.EditCategory("Media Source");
137 Объявляет — TArray<UObject*> Outers;
138 Вызывает SourceHandle->GetOuterObjects(Outers)
140 Если (Outers.IsEmpty())
142   Завершает вызов без значения
145 Объявляет — UMediaStream* MediaStream = Cast<UMediaStream>(Outers[0]);
147 Если (!MediaStream)
149   Завершает вызов без значения
152 Объявляет — const IMediaStreamSchemeHandler::FCustomWidgets WidgetRows = FMediaStreamWidgets::GenerateSourceSchemeRows(MediaStream);
154 Если (WidgetRows.CustomRows.IsEmpty())
156   Завершает вызов без значения
159 Перебор — for (const IMediaStreamSchemeHandler::FWidgetRow& WidgetRow : WidgetRows.CustomRows)
161   Если (!WidgetRow.SourceProperty)
163     Переходит к следующей итерации — continue;
166   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = SourceHandle->GetChildHandle(WidgetRow.SourceProperty->GetFName());
168   Операция — SourceCategory.AddProperty(ChildHandle) .IsEnabled(WidgetRow.Enabled) .Visibility(WidgetRow.Visibility) .DisplayName(WidgetRow.Name) .CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(WidgetRow.Name) ] .ValueContent() [ WidgetRow.Widget ]
```

<a id="sym-257613"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddDetailsCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 186 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddDetailsCategory(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 186–194

```
188 Объявляет — IDetailCategoryBuilder& MediaDetailsCategory = InDetailBuilder.EditCategory("Media Details");
190 Операция — MediaDetailsCategory.AddCustomRow(LOCTEXT("Details", "Details")) [ FMediaStreamWidgets::CreateTextureDetailsWidget(GetMediaStream()) ]
```

<a id="sym-257614"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddTextureCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 196 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddTextureCategory(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 196–220

```
198 Объявляет — TSharedPtr<IPropertyHandle> PlayerHandle = InDetailBuilder.GetProperty(UMediaStream::GetPlayerPropertyName());
199 Объявляет — TSharedPtr<IPropertyHandle> MediaTextureHandle = PlayerHandle->GetChildHandle("MediaTexture");
200 Объявляет — TSharedPtr<IPropertyHandle> TextureConfigHandle = PlayerHandle->GetChildHandle("TextureConfig");
202 Если (!MediaTextureHandle.IsValid() && !TextureConfigHandle.IsValid())
204   Завершает вызов без значения
207 Объявляет — IDetailCategoryBuilder& MediaTextureCategory = InDetailBuilder.EditCategory("Media Texture");
209 Если (MediaTextureHandle.IsValid())
211   Вызывает MediaTextureHandle->MarkHiddenByCustomization()
212   Вызывает MediaTextureCategory.AddProperty(MediaTextureHandle)
215 Если (TextureConfigHandle.IsValid())
217   Вызывает TextureConfigHandle->MarkHiddenByCustomization()
218   Вызывает MediaTextureCategory.AddProperty(TextureConfigHandle)
```

<a id="sym-257615"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddCacheCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 222 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddCacheCategory(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 222–267

```
224 Объявляет — TSharedPtr<IPropertyHandle> PlayerHandle = InDetailBuilder.GetProperty(UMediaStream::GetPlayerPropertyName());
225 Объявляет — TSharedPtr<IPropertyHandle> PlayerConfigHandle = PlayerHandle->GetChildHandle("PlayerConfig");
227 Если (!PlayerConfigHandle.IsValid())
229   Завершает вызов без значения
232 Объявляет — TSharedPtr<IPropertyHandle> UseLocalCacheHandle = PlayerConfigHandle->GetChildHandle("bUseLocalCache");
233 Объявляет — TSharedPtr<IPropertyHandle> CacheAheadHandle = PlayerConfigHandle->GetChildHandle("CacheAhead");
234 Объявляет — TSharedPtr<IPropertyHandle> CacheBehindHandle = PlayerConfigHandle->GetChildHandle("CacheBehind");
235 Объявляет — TSharedPtr<IPropertyHandle> CacheBehindGameHandle = PlayerConfigHandle->GetChildHandle("CacheBehindGame");
237 Если (!UseLocalCacheHandle.IsValid() && !CacheAheadHandle.IsValid() && !CacheBehindHandle.IsValid() && !CacheBehindGameHandle.IsValid())
239   Завершает вызов без значения
242 Объявляет — IDetailCategoryBuilder& MediaCacheCategory = InDetailBuilder.EditCategory("Media Cache");
244 Если (UseLocalCacheHandle.IsValid())
246   Вызывает UseLocalCacheHandle->MarkHiddenByCustomization()
247   Вызывает MediaCacheCategory.AddProperty(UseLocalCacheHandle)
250 Если (CacheAheadHandle.IsValid())
252   Вызывает CacheAheadHandle->MarkHiddenByCustomization()
253   Вызывает MediaCacheCategory.AddProperty(CacheAheadHandle)
256 Если (CacheBehindHandle.IsValid())
258   Вызывает CacheBehindHandle->MarkHiddenByCustomization()
259   Вызывает MediaCacheCategory.AddProperty(CacheBehindHandle)
262 Если (CacheBehindGameHandle.IsValid())
264   Вызывает CacheBehindGameHandle->MarkHiddenByCustomization()
265   Вызывает MediaCacheCategory.AddProperty(CacheBehindGameHandle)
```

<a id="sym-257616"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddPlayerCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 269 · function

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddPlayerCategory(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 269–292

```
271 Объявляет — TSharedPtr<IPropertyHandle> PlayerHandle = InDetailBuilder.GetProperty(UMediaStream::GetPlayerPropertyName());
272 Вызывает PlayerHandle->MarkHiddenByCustomization()
274 Объявляет — IDetailCategoryBuilder& MediaPlayerCategory = InDetailBuilder.EditCategory("Media Player");
276 Объявляет — const TArray<FName> PropertyNames = { "RequestedSeekFrame", "PlaybackState", "PlaylistIndex", "PlayerConfig", "bReadOnly" };
284 Перебор — for (const FName& PropertyName : PropertyNames)
286   Если (TSharedPtr<IPropertyHandle> PropertyHandle = PlayerHandle->GetChildHandle(PropertyName))
288     Вызывает PropertyHandle->MarkHiddenByCustomization()
289     Вызывает MediaPlayerCategory.AddProperty(PropertyHandle)
```

<a id="sym-257617"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.cpp, строка 294 · function

```
UMediaStream * UE::MediaStreamEditor::FMediaStreamCustomization::GetMediaStream() const
```

AST · строки 294–305

```
296 Перебор — for (const TWeakObjectPtr<UMediaStream>& MediaStreamPtr : MediaStreamsList)
298   Если (UMediaStream* MediaStream = MediaStreamPtr.Get())
300     Возвращает MediaStream
304 Возвращает nullptr
```

<a id="sym-257618"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::MakeInstance

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 28 · function

```
TSharedRef<IDetailCustomization> UE::MediaStreamEditor::FMediaStreamCustomization::MakeInstance()
```

AST · строки 28–31

```
30 Возвращает MakeShared<FMediaStreamCustomization>()
```

<a id="sym-257619"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::~FMediaStreamCustomization

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 33 · prototype

```
UE::MediaStreamEditor::FMediaStreamCustomization::~FMediaStreamCustomization()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257620"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::CustomizeDetails

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 36 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257609)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-257621"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::GetMediaStream

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 44 · prototype

```
UMediaStream * UE::MediaStreamEditor::FMediaStreamCustomization::GetMediaStream() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257617)

Комментарий исходника

```
Returns the first media stream being edited.
```

<a id="sym-257622"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddControlCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 47 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddControlCategory(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257610)

Комментарий исходника

```
Adds a scrubbable track and media control buttons
```

<a id="sym-257623"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddSourceCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 50 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddSourceCategory(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257612)

Комментарий исходника

```
Adds options for the media source.
```

<a id="sym-257624"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddDetailsCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 53 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddDetailsCategory(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257613)

Комментарий исходника

```
Adds media and player details.
```

<a id="sym-257625"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddTextureCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 56 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddTextureCategory(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257614)

Комментарий исходника

```
Adds media texture object and options.
```

<a id="sym-257626"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddCacheCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 59 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddCacheCategory(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257615)

Комментарий исходника

```
Adds media cache settings.
```

<a id="sym-257627"></a>

## UE::MediaStreamEditor::FMediaStreamCustomization::AddPlayerCategory

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamCustomization.h, строка 62 · prototype

```
void UE::MediaStreamEditor::FMediaStreamCustomization::AddPlayerCategory(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0258.md#sym-257616)

Комментарий исходника

```
Adds player config options.
```

<a id="sym-257628"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::Customize

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.cpp, строка 23 · function

```
IMediaStreamSchemeHandler::FCustomWidgets UE::MediaStreamEditor::FMediaStreamSourceCustomization::Customize(UMediaStream * InMediaStream)
```

AST · строки 23–38

```
25 Если (!IsValid(InMediaStream))
27   Возвращает {}
30 Записывает в MediaStream значение InMediaStream
32 Объявляет — IMediaStreamSchemeHandler::FCustomWidgets CustomWidgets;
34 Вызывает AddSourceSchemeSelector(CustomWidgets)
35 Вызывает AddSchemeCustomizations(CustomWidgets)
37 Возвращает CustomWidgets
```

<a id="sym-257629"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelector

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.cpp, строка 40 · function

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelector(IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

AST · строки 40–68

```
42 Объявляет — TSharedRef<SGridPanel> SchemeSelector = MakeShared<SGridPanel>();
44 Вызывает AddSourceSchemeSelectRow(SchemeSelector, 0, TEXT("None"))
45 Вызывает AddSourceSchemeSelectRow(SchemeSelector, 1, TEXT("File"))
46 Вызывает AddSourceSchemeSelectRow(SchemeSelector, 2, TEXT("Asset"))
61 Вызывает InOutCustomWidgets.CustomRows.Add({ LOCTEXT("SourceSchemeName", "Scheme"), SchemeSelector, /* Enabled */ true, EVisibility::Visible, FMediaStreamSource::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMediaStreamSource, Scheme)) })
```

<a id="sym-257630"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelectRow

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.cpp, строка 70 · function

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelectRow(TSharedRef<SGridPanel> InContainer,int32 InRow,const FName & InName)
```

AST · строки 70–101

```
72 Объявляет — TWeakObjectPtr<UMediaStream> MediaStreamWeak = MediaStream;
74 Операция — InContainer->AddSlot(0, InRow) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 2.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "Menu.RadioButton") .IsChecked_Static(&FMediaStreamSourceCustomization::GetSourceCheckBoxState, MediaStreamWeak, InName) .OnCheckStateChanged_Static(&FMediaStreamSourceCustomization::OnSourceCheckBoxStateChanged, MediaStreamWeak, InName) ]
85 Операция — InContainer->AddSlot(1, InRow) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.f, 2.f, 5.f, 2.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FMargin(5.f, 1.f)) .ButtonStyle(FAppStyle::Get(), TEXT("NoBorder")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(InName)) ] ]
```

<a id="sym-257631"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::GetSourceCheckBoxState

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.cpp, строка 103 · function

```
ECheckBoxState UE::MediaStreamEditor::FMediaStreamSourceCustomization::GetSourceCheckBoxState(TWeakObjectPtr<UMediaStream> InMediaStreamWeak,FName InSourceScheme)
```

AST · строки 103–114

```
105 Если (UMediaStream* MediaStream = InMediaStreamWeak.Get())
107   Если (MediaStream->GetSource().Scheme == InSourceScheme )
109     Возвращает ECheckBoxState::Checked
113 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-257632"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::OnSourceCheckBoxStateChanged

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.cpp, строка 116 · function

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::OnSourceCheckBoxStateChanged(ECheckBoxState InState,TWeakObjectPtr<UMediaStream> InMediaStreamWeak,FName InSourceScheme)
```

AST · строки 116–122

```
118 Если (UMediaStream* MediaStream = InMediaStreamWeak.Get())
120   Вызывает FMediaStreamSchemeHandlerLibrary::SetSource(MediaStream, InSourceScheme, "")
```

<a id="sym-257633"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSchemeCustomizations

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.cpp, строка 124 · function

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSchemeCustomizations(IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

AST · строки 124–133

```
126 Объявляет — const FMediaStreamSchemeHandlerManager& Manager = FMediaStreamSchemeHandlerManager::Get();
127 Объявляет — const TArray<FName> Schemes = Manager.GetSchemeHandlerNames();
129 Перебор — for (const FName& Scheme : Schemes)
131   Вызывает Manager.GetHandlerTypeForScheme(Scheme)->CreatePropertyCustomization(MediaStream, InOutCustomWidgets)
```

<a id="sym-257634"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::~FMediaStreamSourceCustomization

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 28 · prototype

```
UE::MediaStreamEditor::FMediaStreamSourceCustomization::~FMediaStreamSourceCustomization()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-257635"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::Customize

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 31 · prototype

```
IMediaStreamSchemeHandler::FCustomWidgets UE::MediaStreamEditor::FMediaStreamSourceCustomization::Customize(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257628)

Комментарий исходника

```
Produces widgets for scheme customizations
```

<a id="sym-257636"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::GetSourceCheckBoxState

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 35 · prototype

```
ECheckBoxState UE::MediaStreamEditor::FMediaStreamSourceCustomization::GetSourceCheckBoxState(TWeakObjectPtr<UMediaStream> InMediaStreamWeak,FName InSourceScheme)
```

[Разбор связанной реализации](symbols-0258.md#sym-257631)

Комментарий исходника

```
Whether a particular scheme is active.
```

<a id="sym-257637"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::OnSourceCheckBoxStateChanged

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 38 · prototype

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::OnSourceCheckBoxStateChanged(ECheckBoxState InState,TWeakObjectPtr<UMediaStream> InMediaStreamWeak,FName InSourceScheme)
```

[Разбор связанной реализации](symbols-0258.md#sym-257632)

Комментарий исходника

```
Changes the source to a new scheme.
```

<a id="sym-257638"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelector

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 44 · prototype

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelector(IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257629)

Комментарий исходника

```
Adds the scheme selector widget. @see AddSourceSchemeSelectRow.
```

<a id="sym-257639"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelectRow

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 47 · prototype

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSourceSchemeSelectRow(TSharedRef<SGridPanel> InContainer,int32 InRow,const FName & InName)
```

[Разбор связанной реализации](symbols-0258.md#sym-257630)

Комментарий исходника

```
Adds the widget for a particular scheme type.
```

<a id="sym-257640"></a>

## UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSchemeCustomizations

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/MediaStreamSourceCustomization.h, строка 50 · prototype

```
void UE::MediaStreamEditor::FMediaStreamSourceCustomization::AddSchemeCustomizations(IMediaStreamSchemeHandler::FCustomWidgets & InOutCustomWidgets)
```

[Разбор связанной реализации](symbols-0258.md#sym-257633)

Комментарий исходника

```
Adds a customization for a particular scheme.
```

<a id="sym-257641"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::Construct

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.cpp, строка 18 · function

```
void UE::MediaStreamEditor::SMediaStreamMediaDetails::Construct(const FArguments & InArgs,UMediaStream * InMediaStream)
```

AST · строки 18–135

```
20 Записывает в MediaStreamWeak значение InMediaStream
22 Объявляет — const ISlateStyle& SlateStyle = FAppStyle::Get();
23 Объявляет — const FName StyleName = TEXT("SmallText");
25 Операция — ChildSlot [ SNew(SHorizontalBox) .Visibility(this, &SMediaStreamMediaDetails::AreDetailsVisible) // Left side. + SHorizontalBox::Slot() [ SNew(SVerticalBox) // Player name. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(MediaPlayerName, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Resolution. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(ResolutionText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Frame rate. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(FrameRateText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Resource size. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(ResourceSizeText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Method. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(MethodText, STextBlock) .TextStyle(SlateStyle, StyleName) ] ] // Right side. + SHorizontalBox::Slot() [ SNew(SVerticalBox) // Format. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(FormatText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // LOD bias. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(LODBiasText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Num mips. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(NumMipsText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Num tiles. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(NumTilesText, STextBlock) .TextStyle(SlateStyle, StyleName) ] ] ]
134 Вызывает UpdateDetails()
```

<a id="sym-257642"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::Tick

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.cpp, строка 137 · function

```
void UE::MediaStreamEditor::SMediaStreamMediaDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 137–142

```
139 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
141 Вызывает UpdateDetails()
```

<a id="sym-257643"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaPlayer

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.cpp, строка 144 · function

```
UMediaPlayer * UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaPlayer() const
```

AST · строки 144–161

```
146 Объявляет — UMediaStream* MediaStream = MediaStreamWeak.Get();
148 Если (!MediaStream)
150   Возвращает nullptr
153 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface();
155 Если (!MediaStreamPlayer)
157   Возвращает nullptr
160 Возвращает MediaStreamPlayer->GetPlayer()
```

<a id="sym-257644"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.cpp, строка 163 · function

```
UMediaTexture * UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaTexture() const
```

AST · строки 163–180

```
165 Объявляет — UMediaStream* MediaStream = MediaStreamWeak.Get();
167 Если (!MediaStream)
169   Возвращает nullptr
172 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface();
174 Если (!MediaStreamPlayer)
176   Возвращает nullptr
179 Возвращает MediaStreamPlayer->GetMediaTexture()
```

<a id="sym-257645"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::AreDetailsVisible

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.cpp, строка 182 · function

```
EVisibility UE::MediaStreamEditor::SMediaStreamMediaDetails::AreDetailsVisible() const
```

AST · строки 182–187

```
184 Возвращает (!!GetMediaPlayer() || !!GetMediaTexture()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-257646"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::UpdateDetails

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.cpp, строка 189 · function

```
void UE::MediaStreamEditor::SMediaStreamMediaDetails::UpdateDetails()
```

AST · строки 189–259

```
191 Объявляет — FName PlayerName;
192 Объявляет — FString Format;
193 Объявляет — float FrameRate = 0.0f;
194 Объявляет — int32 LODBias = 0;
195 Объявляет — FText Method;
196 Объявляет — int32 NumMips = 0;
197 Объявляет — int32 NumTotalTiles = 0;
198 Объявляет — int64 ResourceSize = 0;
199 Объявляет — int32 SurfaceWidth = 0;
200 Объявляет — int32 SurfaceHeight = 0;
202 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
203 Объявляет — UMediaTexture* MediaTexture = GetMediaTexture();
205 Если (!MediaPlayer && !MediaTexture)
207   Завершает вызов без значения
210 Если (MediaPlayer)
212   Записывает в PlayerName значение MediaPlayer->GetPlayerName()
213   Записывает в FrameRate значение MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE)
214   Записывает в Format значение MediaPlayer->GetVideoTrackType(INDEX_NONE, INDEX_NONE)
215   Объявляет — FIntPoint NumTiles(EForceInit::ForceInitToZero);
216   Вызывает MediaPlayer->GetMediaInfo<FIntPoint>(NumTiles, UMediaPlayer::MediaInfoNameSourceNumTiles.Resolve())
217   Записывает в NumTotalTiles значение NumTiles.X * NumTiles.Y
220 Если (MediaTexture)
222   Записывает в LODBias значение MediaTexture->GetCachedLODBias()
223   Записывает в Method значение MediaTexture->IsCurrentlyVirtualTextured() ? LOCTEXT("MethodVirtualStreamed", "Virtual Streamed") : (!MediaTexture->IsStreamable() ? LOCTEXT("QuickInfo_MethodNotStreamed", "Not Streamed") : LOCTEXT("MethodStreamed", "Streamed"))
227   Записывает в NumMips значение MediaTexture->GetTextureNumMips()
228   Записывает в ResourceSize значение (MediaTexture->GetResourceSizeBytes(EResourceSizeMode::Exclusive) + 512) / 1024
229   Записывает в SurfaceWidth значение static_cast<int32>(MediaTexture->GetSurfaceWidth())
230   Записывает в SurfaceHeight значение static_cast<int32>(MediaTexture->GetSurfaceHeight())
234 Вызывает MediaPlayerName->SetText(FText::Format(LOCTEXT("Player", "Player: {0}"), FText::FromName(PlayerName)))
237 Вызывает FormatText->SetText(FText::Format(LOCTEXT("Format", "Format: {0}"), FText::FromString(Format)))
240 Вызывает FrameRateText->SetText(FText::Format(LOCTEXT("FrameRate", "Frame Rate: {0}"), FText::AsNumber(FrameRate)))
243 Вызывает LODBiasText->SetText(FText::Format(LOCTEXT("LODBias", "Combined LOD Bias: {0}"), FText::AsNumber(LODBias)))
246 Вызывает MethodText->SetText(FText::Format(LOCTEXT("Method", "Method: {0}"), Method))
248 Вызывает NumMipsText->SetText(FText::Format(LOCTEXT("NumberOfMips", "Mips: {0}"), FText::AsNumber(NumMips)))
251 Вызывает NumTilesText->SetText(FText::Format(LOCTEXT("NumberOfTiles", "Tiles: {0}"), FText::AsNumber(NumTotalTiles)))
254 Вызывает ResolutionText->SetText(FText::Format(LOCTEXT("Resolution", "Resolution: {0}x{1}"), FText::AsNumber(SurfaceWidth), FText::AsNumber(SurfaceHeight)))
257 Вызывает ResourceSizeText->SetText(FText::Format(LOCTEXT("ResourceSize", "Resource Size: {0} KB"), FText::AsNumber(ResourceSize)))
```

<a id="sym-257647"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::SLATE_BEGIN_ARGS

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 23 · function

```
UE::MediaStreamEditor::SMediaStreamMediaDetails::SLATE_BEGIN_ARGS(SMediaStreamMediaDetails)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-257648"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::SLATE_END_ARGS

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 25 · prototype

```
UE::MediaStreamEditor::SMediaStreamMediaDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-257649"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::Tick

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 30 · prototype

```
void UE::MediaStreamEditor::SMediaStreamMediaDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257642)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-257650"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaPlayer

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 48 · prototype

```
UMediaPlayer * UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257643)

Комментарий исходника

```
Retrieves the media player.
```

<a id="sym-257651"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaTexture

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 51 · prototype

```
UMediaTexture * UE::MediaStreamEditor::SMediaStreamMediaDetails::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257644)

Комментарий исходника

```
Retrieves the media texture.
```

<a id="sym-257652"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::AreDetailsVisible

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 54 · prototype

```
EVisibility UE::MediaStreamEditor::SMediaStreamMediaDetails::AreDetailsVisible() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257645)

Комментарий исходника

```
Determines whether the entire widget should be visible.
```

<a id="sym-257653"></a>

## UE::MediaStreamEditor::SMediaStreamMediaDetails::UpdateDetails

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaDetails.h, строка 57 · prototype

```
void UE::MediaStreamEditor::SMediaStreamMediaDetails::UpdateDetails()
```

[Разбор связанной реализации](symbols-0258.md#sym-257646)

Комментарий исходника

```
Updates our widgets to reflect the current state.
```

<a id="sym-257654"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::Construct

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.cpp, строка 16 · function

```
void UE::MediaStreamEditor::SMediaStreamMediaTrack::Construct(const FArguments & InArgs,const TArray<UMediaStream * > & InMediaStreams)
```

AST · строки 16–36

```
18 Вызывает MediaStreamsWeak.Reserve(InMediaStreams.Num())
20 Перебор — for (UMediaStream* MediaStream : InMediaStreams)
22   Вызывает MediaStreamsWeak.Add(MediaStream)
25 Вызывает SetCanTick(true)
27 Операция — ChildSlot [ SAssignNew(Content, SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateTrack() ] ]
```

<a id="sym-257655"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::Tick

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.cpp, строка 38 · function

```
void UE::MediaStreamEditor::SMediaStreamMediaTrack::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 38–65

```
40 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
42 Объявляет — TArray<UMediaPlayer*> MediaPlayers = GetMediaPlayers();
43 Объявляет — bool bNeedsUpdate = MediaPlayers.Num() != MediaPlayersWeak.Num();
45 Если (!bNeedsUpdate)
47   Цикл — for (int32 Index = 0; Index < MediaPlayersWeak.Num(); ++Index)
49     Объявляет — UMediaPlayer* MediaPlayer = MediaPlayersWeak[Index].Get();
51     Если (MediaPlayer != MediaPlayers[Index])
53       Записывает в bNeedsUpdate значение true
54       Выходит из ближайшего цикла или switch — break;
59 Если (!bNeedsUpdate)
61   Завершает вызов без значения
64 Вызывает Content->SetContent(CreateTrack())
```

<a id="sym-257656"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::GetMediaPlayers

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.cpp, строка 67 · function

```
TArray<UMediaPlayer * > UE::MediaStreamEditor::SMediaStreamMediaTrack::GetMediaPlayers() const
```

AST · строки 67–87

```
69 Объявляет — TArray<UMediaPlayer*> MediaPlayers;
70 Вызывает MediaPlayers.Reserve(MediaStreamsWeak.Num())
72 Перебор — for (const TWeakObjectPtr<UMediaStream>& MediaStreamWeak : MediaStreamsWeak)
74   Если (UMediaStream* MediaStream = MediaStreamWeak.Get())
76     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
78       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
80         Вызывает MediaPlayers.Add(MediaPlayer)
86 Возвращает MediaPlayers
```

<a id="sym-257657"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::CreateTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.cpp, строка 89 · function

```
TSharedRef<SWidget> UE::MediaStreamEditor::SMediaStreamMediaTrack::CreateTrack()
```

AST · строки 89–118

```
91 Объявляет — TArray<UMediaPlayer*> MediaPlayers = GetMediaPlayers();
93 Если (MediaPlayers.IsEmpty())
95   Возвращает SNullWidget::NullWidget
98 Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
100 Если (!MediaPlayerEditorModule)
102   Возвращает SNullWidget::NullWidget
105 Вызывает MediaPlayersWeak.Empty(MediaPlayers.Num())
107 Перебор — for (UMediaPlayer* MediaPlayer : MediaPlayers)
109   Вызывает MediaPlayersWeak.Add(MediaPlayer)
112 Объявляет — const TSharedRef<IMediaPlayerSlider> MediaPlayerSlider = MediaPlayerEditorModule->CreateMediaPlayerSliderWidget(MediaPlayersWeak);
114 Вызывает MediaPlayerSlider->SetSliderHandleColor(FSlateColor(EStyleColor::AccentBlue))
115 Вызывает MediaPlayerSlider->SetVisibleWhenInactive(EVisibility::Visible)
117 Возвращает MediaPlayerSlider
```

<a id="sym-257658"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::SLATE_BEGIN_ARGS

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.h, строка 21 · function

```
UE::MediaStreamEditor::SMediaStreamMediaTrack::SLATE_BEGIN_ARGS(SMediaStreamMediaTrack)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-257659"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::SLATE_END_ARGS

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.h, строка 23 · prototype

```
UE::MediaStreamEditor::SMediaStreamMediaTrack::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-257660"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::Tick

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.h, строка 28 · prototype

```
void UE::MediaStreamEditor::SMediaStreamMediaTrack::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257655)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-257661"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::GetMediaPlayers

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.h, строка 42 · prototype

```
TArray<UMediaPlayer * > UE::MediaStreamEditor::SMediaStreamMediaTrack::GetMediaPlayers() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257656)

Комментарий исходника

```
Returns the currently active media player. May different from @see MediaPlayerWeak.
```

<a id="sym-257662"></a>

## UE::MediaStreamEditor::SMediaStreamMediaTrack::CreateTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamMediaTrack.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::MediaStreamEditor::SMediaStreamMediaTrack::CreateTrack()
```

[Разбор связанной реализации](symbols-0258.md#sym-257657)

Комментарий исходника

```
Creates the track widget.
```

<a id="sym-257663"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Construct

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 26 · function

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::Construct(const FArguments & InArgs,const TArray<UMediaStream * > & InMediaStreams)
```

AST · строки 26–185

```
28 Вызывает MediaStreamsWeak.Reserve(InMediaStreams.Num())
30 Перебор — for (UMediaStream* MediaStream : InMediaStreams)
32   Вызывает MediaStreamsWeak.Add(MediaStream)
35 Объявляет — const ISlateStyle* MediaStreamStyle = &FMediaStreamEditorStyle::Get().Get();
37 Операция — ChildSlot [ SNew(SWrapBox) .Orientation(Orient_Horizontal) .UseAllottedSize(true) .HAlign(HAlign_Center) .InnerSlotPadding(FVector2D::ZeroVector) // Open button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .Visibility(this, &SMediaStreamPlaybackControls::Open_GetVisibility) .OnClicked(this, &SMediaStreamPlaybackControls::Open_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.OpenMedia.Small")) .ToolTipText(LOCTEXT("Open Media", "Opens the current media, if the source is valid.")) ] ] // Close button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .Visibility(this, &SMediaStreamPlaybackControls::Close_GetVisibility) .OnClicked(this, &SMediaStreamPlaybackControls::Close_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.CloseMedia.Small")) .ToolTipText(LOCTEXT("Close Media", "Closes the currently opened media.")) ] ] // Rewind button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaStreamPlaybackControls::Rewind_IsEnabled) .OnClicked(this, &SMediaStreamPlaybackControls::Rewind_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.RewindMedia.Small")) .ToolTipText(LOCTEXT("Rewind", "Rewind the media to the beginning")) ] ] // Reverse button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaStreamPlaybackControls::Reverse_IsEnabled) .OnClicked(this, &SMediaStreamPlaybackControls::Reverse_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.ReverseMedia.Small")) .ToolTipText(LOCTEXT("Reverse", "Reverse media playback")) ] ] // Play button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .Visibility(this, &SMediaStreamPlaybackControls::Play_GetVisibility) .IsEnabled(this, &SMediaStreamPlaybackControls::Play_IsEnabled) .OnClicked(this, &SMediaStreamPlaybackControls::Play_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.PlayMedia.Small")) .ToolTipText(LOCTEXT("Play", "Start media playback")) ] ] // Pause button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .Visibility(this, &SMediaStreamPlaybackControls::Pause_GetVisibility) .IsEnabled(this, &SMediaStreamPlaybackControls::Pause_IsEnabled) .OnClicked(this, &SMediaStreamPlaybackControls::Pause_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.PauseMedia.Small")) .ToolTipText(LOCTEXT("Pause", "Pause media playback")) ] ] // Forward button. + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaStreamPlaybackControls::Forward_IsEnabled) .OnClicked(this, &SMediaStreamPlaybackControls::Forward_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(MediaStreamStyle->GetBrush("MediaStreamEditor.ForwardMedia.Small")) .RenderTransform(FSlateRenderTransform(TTransform2<float>(TQuat2<float>(PI), FVector2f(20.f, 20.f)))) .ToolTipText(LOCTEXT("Forward", "Fast forward media playback")) ] ] // Add Media Track + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(4.f, 4.f, 4.f, 3.f)) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaStreamPlaybackControls::AddTrack_GetEnabled) .OnClicked(this, &SMediaStreamPlaybackControls::AddTrack_OnClicked) .ButtonStyle(FMediaStreamEditorStyle::Get(), "MediaButtons") .ToolTipText(this, &SMediaStreamPlaybackControls::AddTrack_GetToolTip) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AddTrack", "Add Track")) ] ] ]
```

<a id="sym-257664"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaStreams

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 187 · function

```
TArray<UMediaStream * > UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaStreams() const
```

AST · строки 187–201

```
189 Объявляет — TArray<UMediaStream*> MediaStreams;
190 Вызывает MediaStreams.Reserve(MediaStreamsWeak.Num())
192 Перебор — for (const TWeakObjectPtr<UMediaStream>& MediaStreamWeak : MediaStreamsWeak)
194   Если (UMediaStream* MediaStream = MediaStreamWeak.Get())
196     Вызывает MediaStreams.Add(MediaStream)
200 Возвращает MediaStreams
```

<a id="sym-257665"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaPlayers

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 203 · function

```
TArray<UMediaPlayer * > UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaPlayers() const
```

AST · строки 203–221

```
205 Объявляет — TArray<UMediaStream*> MediaStreams = GetMediaStreams();
206 Объявляет — TArray<UMediaPlayer*> MediaPlayers;
207 Вызывает MediaPlayers.Reserve(MediaStreams.Num())
209 Перебор — for (UMediaStream* MediaStream : MediaStreams)
211   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
213     Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
215       Вызывает MediaPlayers.Add(MediaPlayer)
220 Возвращает MediaPlayers
```

<a id="sym-257666"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackState

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 223 · function

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackState(EMediaStreamPlaybackState InState)
```

AST · строки 223–263

```
225 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
227   Если (FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
229     Переходит к следующей итерации — continue;
232   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
234     Если (MediaStreamPlayer->IsReadOnly())
236       Переходит к следующей итерации — continue;
239     Выбор ветви — switch (InState)
241       Ветка EMediaStreamPlaybackState::Play
243         Объявляет — const float RequestedRate = FMath::Abs(MediaStreamPlayer->GetPlayerConfig().Rate);
245         Если (RequestedRate != MediaStreamPlayer->GetPlayerConfig().Rate)
247           Объявляет — FMediaStreamPlayerConfig PlayerConfig = MediaStreamPlayer->GetPlayerConfig();
248           Записывает в PlayerConfig.Rate значение RequestedRate
250           Вызывает MediaStreamPlayer->SetPlayerConfig(PlayerConfig)
253         Вызывает MediaStreamPlayer->Play()
254         Выходит из ближайшего цикла или switch — break;
257       Ветка EMediaStreamPlaybackState::Pause
258         Вызывает MediaStreamPlayer->Pause()
259         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-257667"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackDirection

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 265 · function

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackDirection(EMediaStreamPlaybackDirection InDirection)
```

AST · строки 265–293

```
267 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
269   Если (FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
271     Переходит к следующей итерации — continue;
274   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
276     Если (MediaStreamPlayer->IsReadOnly())
278       Переходит к следующей итерации — continue;
281     Объявляет — const float RequestedRate = FMath::Abs(MediaStreamPlayer->GetPlayerConfig().Rate) * (InDirection == EMediaStreamPlaybackDirection::Forward ? 1.f : -1.f);
284     Если (RequestedRate != MediaStreamPlayer->GetPlayerConfig().Rate)
286       Объявляет — FMediaStreamPlayerConfig PlayerConfig = MediaStreamPlayer->GetPlayerConfig();
287       Записывает в PlayerConfig.Rate значение RequestedRate
289       Вызывает MediaStreamPlayer->SetPlayerConfig(PlayerConfig)
```

<a id="sym-257668"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnPlaybackSeek

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 295 · function

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnPlaybackSeek(EMediaStreamPlaybackSeek InPosition)
```

AST · строки 295–331

```
297 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
299   Если (FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
301     Переходит к следующей итерации — continue;
304   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
306     Если (MediaStreamPlayer->IsReadOnly())
308       Переходит к следующей итерации — continue;
311     Выбор ветви — switch (InPosition)
313       Ветка EMediaStreamPlaybackSeek::Previous
314         Вызывает MediaStreamPlayer->Previous()
315         Выходит из ближайшего цикла или switch — break;
317       Ветка EMediaStreamPlaybackSeek::Start
318         Вызывает MediaStreamPlayer->Rewind()
319         Выходит из ближайшего цикла или switch — break;
321       Ветка EMediaStreamPlaybackSeek::End
322         Вызывает MediaStreamPlayer->FastForward()
323         Выходит из ближайшего цикла или switch — break;
325       Ветка EMediaStreamPlaybackSeek::Next
326         Вызывает MediaStreamPlayer->Next()
327         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-257669"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::IsRateSupported

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 333 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::IsRateSupported(float InRate) const
```

AST · строки 333–344

```
335 Перебор — for (UMediaPlayer* MediaPlayer : GetMediaPlayers())
337   Если (MediaPlayer->SupportsRate(InRate, /* Unthinned */ true))
339     Возвращает true
343 Возвращает false
```

<a id="sym-257670"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 346 · function

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_GetVisibility() const
```

AST · строки 346–370

```
348 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
350   Если (MediaStream->HasValidSource())
352     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
354       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
356         Если (!MediaPlayer->IsReady())
358           Возвращает EVisibility::Visible
361       Иначе
363         Возвращает EVisibility::Visible
369 Возвращает EVisibility::Collapsed
```

<a id="sym-257671"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 372 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_OnClicked()
```

AST · строки 372–383

```
374 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
376   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
378     Вызывает MediaStreamPlayer->OpenSource()
382 Возвращает FReply::Handled()
```

<a id="sym-257672"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 385 · function

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_GetVisibility() const
```

AST · строки 385–408

```
387 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
389   Если (MediaStream->HasValidSource())
391     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
393       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
395         Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
397           Если (!MediaPlayer->IsClosed())
399             Возвращает EVisibility::Visible
407 Возвращает EVisibility::Collapsed
```

<a id="sym-257673"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 410 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_OnClicked()
```

AST · строки 410–421

```
412 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
414   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
416     Вызывает MediaStreamPlayer->Close()
420 Возвращает FReply::Handled()
```

<a id="sym-257674"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 423 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_IsEnabled() const
```

AST · строки 423–445

```
425 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
427   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
429     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
431       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
433         Если (MediaPlayer->IsReady() && MediaPlayer->SupportsSeeking() && MediaPlayer->GetTime() > FTimespan::Zero())
437           Возвращает true
444 Возвращает false
```

<a id="sym-257675"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 447 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_OnClicked()
```

AST · строки 447–451

```
449 Вызывает OnPlaybackSeek(EMediaStreamPlaybackSeek::Previous)
450 Возвращает FReply::Handled()
```

<a id="sym-257676"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 453 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_IsEnabled() const
```

AST · строки 453–475

```
455 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
457   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
459     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
461       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
463         Объявляет — const float Rate = FMath::Abs(MediaPlayer->GetRate());
465         Если (MediaPlayer->IsReady() && IsRateSupported(Rate > 0 ? -Rate : -1.f))
467           Возвращает true
474 Возвращает false
```

<a id="sym-257677"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 477 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_OnClicked()
```

AST · строки 477–481

```
479 Вызывает OnChangePlaybackDirection(EMediaStreamPlaybackDirection::Backward)
480 Возвращает FReply::Handled()
```

<a id="sym-257678"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 483 · function

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_GetVisibility() const
```

AST · строки 483–503

```
485 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
487   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
489     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
491       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
493         Если (!MediaPlayer->IsPlaying())
495           Возвращает EVisibility::Visible
502 Возвращает EVisibility::Collapsed
```

<a id="sym-257679"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 505 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_IsEnabled() const
```

AST · строки 505–526

```
507 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
509   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
511     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
513       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
515         Если (MediaPlayer->IsReady() && (!MediaPlayer->IsPlaying() || (MediaPlayer->GetRate() != 1.0f)))
518           Возвращает true
525 Возвращает false
```

<a id="sym-257680"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 528 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_OnClicked()
```

AST · строки 528–532

```
530 Вызывает OnChangePlaybackState(EMediaStreamPlaybackState::Play)
531 Возвращает FReply::Handled()
```

<a id="sym-257681"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 534 · function

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_GetVisibility() const
```

AST · строки 534–554

```
536 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
538   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
540     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
542       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
544         Если (MediaPlayer->CanPause() && !MediaPlayer->IsPaused())
546           Возвращает EVisibility::Visible
553 Возвращает EVisibility::Collapsed
```

<a id="sym-257682"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 556 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_IsEnabled() const
```

AST · строки 556–576

```
558 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
560   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
562     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
564       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
566         Если (MediaPlayer->CanPause() && !MediaPlayer->IsPaused())
568           Возвращает true
575 Возвращает false
```

<a id="sym-257683"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 578 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_OnClicked()
```

AST · строки 578–582

```
580 Вызывает OnChangePlaybackState(EMediaStreamPlaybackState::Pause)
581 Возвращает FReply::Handled()
```

<a id="sym-257684"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 584 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_IsEnabled() const
```

AST · строки 584–604

```
586 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
588   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
590     Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
592       Если (UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer())
594         Если (MediaPlayer->IsReady())
596           Возвращает true
603 Возвращает false
```

<a id="sym-257685"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 606 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_OnClicked()
```

AST · строки 606–610

```
608 Вызывает OnPlaybackSeek(EMediaStreamPlaybackSeek::End)
609 Возвращает FReply::Handled()
```

<a id="sym-257686"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 612 · function

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetEnabled() const
```

AST · строки 612–623

```
614 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
616   Если (!FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream) && FMediaStreamEditorSequencerLibrary::CanAddTrack(MediaStream))
618     Возвращает true
622 Возвращает false
```

<a id="sym-257687"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetToolTip

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 625 · function

```
FText UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetToolTip() const
```

AST · строки 625–675

```
627 Объявляет — bool bCanAddTrack = false;
628 Объявляет — bool bHasTrack = false;
629 Объявляет — bool bHasAsset = false;
631 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
633   Если (!bCanAddTrack && FMediaStreamEditorSequencerLibrary::CanAddTrack(MediaStream))
635     Записывает в bCanAddTrack значение true
638   Если (!bHasTrack && FMediaStreamEditorSequencerLibrary::HasTrack(MediaStream))
640     Записывает в bHasTrack значение true
643   Если (!bHasAsset && !MediaStream->GetWorld() && !MediaStream->IsIn(GetTransientPackage()))
645     Записывает в bHasAsset значение true
649 Объявляет — TArray<FText> ToolTips;
651 Если (!bCanAddTrack)
653   Вызывает ToolTips.Add(LOCTEXT("CannotAddTrackToolTip", "Note: A track cannot be added."))
656 Если (bHasTrack)
658   Вызывает ToolTips.Add(LOCTEXT("HasTrackToolTip", "Note: A track has already been added."))
661 Если (bHasAsset)
663   Вызывает ToolTips.Add(LOCTEXT("HasAssetToolTip", "Note: You cannot bind assets from the Content Browser to the Level Sequence. Consider creating a Material Designer Instance."))
666 Если (ToolTips.IsEmpty())
668   Возвращает LOCTEXT("AddTrackToolTip", "Add Track to Level Sequence")
671 Возвращает FText::Format( LOCTEXT("AddTrackWithNotesToolTip", "Add Track to Level Sequence\n\n{0}"), FText::Join(INVTEXT("\n"), ToolTips) )
```

<a id="sym-257688"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.cpp, строка 677 · function

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_OnClicked()
```

AST · строки 677–688

```
679 Перебор — for (UMediaStream* MediaStream : GetMediaStreams())
681   Если (FMediaStreamEditorSequencerLibrary::CanAddTrack(MediaStream))
683     Вызывает FMediaStreamEditorSequencerLibrary::AddTrack(MediaStream)
687 Возвращает FReply::Unhandled()
```

<a id="sym-257689"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::SLATE_BEGIN_ARGS

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 24 · function

```
UE::MediaStreamEditor::SMediaStreamPlaybackControls::SLATE_BEGIN_ARGS(SMediaStreamPlaybackControls)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-257690"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::SLATE_END_ARGS

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 26 · prototype

```
UE::MediaStreamEditor::SMediaStreamPlaybackControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-257691"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaStreams

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 35 · prototype

```
TArray<UMediaStream * > UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaStreams() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257664)

Комментарий исходника

```
Returns the media streams associated with these controls.
```

<a id="sym-257692"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaPlayers

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 38 · prototype

```
TArray<UMediaPlayer * > UE::MediaStreamEditor::SMediaStreamPlaybackControls::GetMediaPlayers() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257665)

Комментарий исходника

```
Returns the media players associated with these controls.
```

<a id="sym-257693"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackState

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 41 · prototype

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackState(EMediaStreamPlaybackState InState)
```

[Разбор связанной реализации](symbols-0258.md#sym-257666)

Комментарий исходника

```
Changes the state of selected media streams.
```

<a id="sym-257694"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackDirection

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 44 · prototype

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnChangePlaybackDirection(EMediaStreamPlaybackDirection InDirection)
```

[Разбор связанной реализации](symbols-0258.md#sym-257667)

Комментарий исходника

```
Changes the state of selected media streams.
```

<a id="sym-257695"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnPlaybackSeek

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 47 · prototype

```
void UE::MediaStreamEditor::SMediaStreamPlaybackControls::OnPlaybackSeek(EMediaStreamPlaybackSeek InPosition)
```

[Разбор связанной реализации](symbols-0258.md#sym-257668)

Комментарий исходника

```
Changes the state of selected media streams.
```

<a id="sym-257696"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::IsRateSupported

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 50 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::IsRateSupported(float InRate) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257669)

Комментарий исходника

```
Returns true if the given rate is supported by the media/player.
```

<a id="sym-257697"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 54 · prototype

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_GetVisibility() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257670)

<a id="sym-257698"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 55 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Open_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257671)

<a id="sym-257699"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 57 · prototype

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_GetVisibility() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257672)

<a id="sym-257700"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 58 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Close_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257673)

<a id="sym-257701"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 60 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_IsEnabled() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257674)

<a id="sym-257702"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 61 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Rewind_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257675)

<a id="sym-257703"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 63 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_IsEnabled() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257676)

<a id="sym-257704"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 64 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Reverse_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257677)

<a id="sym-257705"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 66 · prototype

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_GetVisibility() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257678)

<a id="sym-257706"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 67 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_IsEnabled() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257679)

<a id="sym-257707"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 68 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Play_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257680)

<a id="sym-257708"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_GetVisibility

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 70 · prototype

```
EVisibility UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_GetVisibility() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257681)

<a id="sym-257709"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 71 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_IsEnabled() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257682)

<a id="sym-257710"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 72 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Pause_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257683)

<a id="sym-257711"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_IsEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 74 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_IsEnabled() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257684)

<a id="sym-257712"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 75 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::Forward_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257685)

<a id="sym-257713"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetEnabled

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 77 · prototype

```
bool UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetEnabled() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257686)

<a id="sym-257714"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetToolTip

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 78 · prototype

```
FText UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_GetToolTip() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257687)

<a id="sym-257715"></a>

## UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_OnClicked

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/DetailsPanel/SMediaStreamPlaybackControls.h, строка 79 · prototype

```
FReply UE::MediaStreamEditor::SMediaStreamPlaybackControls::AddTrack_OnClicked()
```

[Разбор связанной реализации](symbols-0258.md#sym-257688)

<a id="sym-257716"></a>

## FMediaStreamEditorModule::StartupModule

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorModule.cpp, строка 19 · function

```
void FMediaStreamEditorModule::StartupModule()
```

AST · строки 19–34

```
21 Объявляет — using namespace UE::MediaStream::Private;
23 Вызывает FMediaStreamEditorStyle::Get()
25 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Вызывает PropertyModule.RegisterCustomClassLayout(UMediaStream::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&UE::MediaStreamEditor::FMediaStreamCustomization::MakeInstance))
30 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().GetModuleChecked<ISequencerModule>(SequencerModuleName);
32 Записывает в MediaStreamObjectSchema значение MakeShared<FMediaStreamObjectSchema>()
33 Вызывает SequencerModule.RegisterObjectSchema(MediaStreamObjectSchema)
```

<a id="sym-257717"></a>

## FMediaStreamEditorModule::ShutdownModule

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorModule.cpp, строка 36 · function

```
void FMediaStreamEditorModule::ShutdownModule()
```

AST · строки 36–47

```
38 Объявляет — using namespace UE::MediaStream::Private;
40 Если (MediaStreamObjectSchema.IsValid())
42   Если (ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>(SequencerModuleName))
44     Вызывает SequencerModule->UnregisterObjectSchema(MediaStreamObjectSchema)
```

<a id="sym-257718"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FMediaStreamEditorModule,MediaStreamEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-257719"></a>

## FMediaStreamEditorModule::StartupModule

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorModule.h, строка 19 · prototype

```
void FMediaStreamEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257716)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-257720"></a>

## FMediaStreamEditorModule::ShutdownModule

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorModule.h, строка 20 · prototype

```
void FMediaStreamEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257717)

<a id="sym-257721"></a>

## FMediaStreamEditorSequencerLibrary::GetLevelSequence

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.cpp, строка 21 · function

```
ULevelSequence * FMediaStreamEditorSequencerLibrary::GetLevelSequence()
```

AST · строки 21–34

```
23 Если (ULevelSequence* FocusedSequence = ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence())
25   Возвращает FocusedSequence
28 Если (ULevelSequence* FocusedSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence())
30   Возвращает FocusedSequence
33 Возвращает nullptr
```

<a id="sym-257722"></a>

## FMediaStreamEditorSequencerLibrary::HasTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.cpp, строка 36 · function

```
bool FMediaStreamEditorSequencerLibrary::HasTrack(UMediaStream * InMediaStream)
```

AST · строки 36–73

```
38 Если (!InMediaStream)
40   Возвращает false
43 Объявляет — ULevelSequence* LevelSequence = GetLevelSequence();
45 Если (!LevelSequence)
47   Возвращает false
50 Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
52 Если (!MovieScene)
54   Возвращает false
57 Объявляет — UWorld* World = LevelSequence->GetWorld();
59 Если (!World)
61   Возвращает false
64 Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(World, LevelSequence);
65 Объявляет — const FGuid MediaStreamId = LevelSequence->FindBindingFromObject(InMediaStream, SharedPlaybackState);
67 Если (MediaStreamId.IsValid())
69   Возвращает !!MovieScene->FindTrack<UMovieSceneMediaTrack>(MediaStreamId)
72 Возвращает false
```

<a id="sym-257723"></a>

## FMediaStreamEditorSequencerLibrary::CanAddTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.cpp, строка 75 · function

```
bool FMediaStreamEditorSequencerLibrary::CanAddTrack(UMediaStream * InMediaStream)
```

AST · строки 75–144

```
77 Если (!InMediaStream)
79   Возвращает false
82 Если (InMediaStream->IsIn(GetTransientPackage()))
84   Возвращает false
87 Объявляет — UObject* MediaObject = InMediaStream->GetSource().Object;
90 Если (!IsValid(MediaObject) || MediaObject->IsA<UMediaStream>())
92   Возвращает false
95 Объявляет — IMediaStreamPlayer* MediaStreamPlayerIntf = InMediaStream->GetPlayer().GetInterface();
97 Если (!MediaStreamPlayerIntf || MediaStreamPlayerIntf->IsReadOnly())
99   Возвращает false
102 Объявляет — UMediaPlayer* MediaPlayer = MediaStreamPlayerIntf->GetPlayer();
104 Если (!MediaPlayer)
106   Возвращает false
109 Объявляет — ULevelSequence* LevelSequence = GetLevelSequence();
111 Если (!LevelSequence)
113   Возвращает false
116 Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
118 Если (!MovieScene)
120   Возвращает false
123 Объявляет — UWorld* World = LevelSequence->GetWorld();
125 Если (!World)
127   Возвращает false
130 Если (InMediaStream->GetWorld() != World)
132   Возвращает false
135 Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(World, LevelSequence);
136 Объявляет — const FGuid MediaStreamId = LevelSequence->FindBindingFromObject(InMediaStream, SharedPlaybackState);
138 Если (MediaStreamId.IsValid())
140   Возвращает !MovieScene->FindTrack<UMovieSceneMediaTrack>(MediaStreamId)
143 Возвращает LevelSequence->CanPossessObject(*InMediaStream, World)
```

<a id="sym-257724"></a>

## FMediaStreamEditorSequencerLibrary::AddTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.cpp, строка 146 · function

```
bool FMediaStreamEditorSequencerLibrary::AddTrack(UMediaStream * InMediaStream)
```

AST · строки 146–254

```
148 Если (!InMediaStream || !CanAddTrack(InMediaStream))
150   Возвращает false
153 Объявляет — IMediaStreamPlayer* MediaStreamPlayerIntf = InMediaStream->GetPlayer().GetInterface();
155 Если (!MediaStreamPlayerIntf || MediaStreamPlayerIntf->IsReadOnly())
157   Возвращает false
160 Объявляет — UMediaPlayer* MediaPlayer = MediaStreamPlayerIntf->GetPlayer();
162 Если (!MediaPlayer)
164   Возвращает false
167 Объявляет — ULevelSequence* LevelSequence = GetLevelSequence();
169 Если (!LevelSequence)
171   Возвращает false
174 Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
176 Если (!MovieScene)
178   Возвращает false
181 Объявляет — UWorld* World = LevelSequence->GetWorld();
183 Если (!World)
185   Возвращает false
188 Если (InMediaStream->GetWorld() != World)
190   Возвращает false
193 Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(World, LevelSequence);
194 Объявляет — FGuid MediaStreamId = LevelSequence->FindBindingFromObject(InMediaStream, SharedPlaybackState);
196 Объявляет — const FString MediaPlayerPath = MediaPlayer->GetPathName();
198 Если (!MediaStreamId.IsValid())
200   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
201   Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(LevelSequence, /* Focus */ false);
202   Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
203   Объявляет — TSharedPtr<ISequencer> Sequencer = LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr;
205   Если (!Sequencer.IsValid())
207     Возвращает false
210   Записывает в MediaStreamId значение FSequencerUtilities::CreateBinding(Sequencer.ToSharedRef(), *InMediaStream)
212   Если (!MediaStreamId.IsValid())
214     Возвращает false
218 Если (MovieScene->FindTrack<UMovieSceneMediaTrack>(MediaStreamId))
220   Возвращает false
223 Объявляет — UMovieSceneMediaTrack* MediaTrack = MovieScene->AddTrack<UMovieSceneMediaTrack>(MediaStreamId);
225 Если (!MediaTrack)
227   Возвращает false
230 Объявляет — TRange<FFrameNumber> Range = MovieScene->GetPlaybackRange();
232 Если (Range.GetLowerBound().IsOpen())
234   Вызывает Range.SetLowerBound(FFrameNumber(0))
237 Если (Range.GetUpperBound().IsOpen() || Range.GetUpperBound().GetValue() == 0)
239   Вызывает Range.SetUpperBound(FFrameNumber(250))
242 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(MediaTrack->CreateNewSection());
243 Записывает в MediaSection->bUseExternalMediaPlayer значение true
244 Записывает в MediaSection->ExternalMediaPlayer значение MediaPlayer
245 Вызывает MediaSection->SetStartFrame(Range.GetLowerBound())
246 Вызывает MediaSection->SetEndFrame(Range.GetUpperBound())
247 Вызывает MediaSection->SetMediaSourceProxy(UE::MovieScene::FRelativeObjectBindingID(MediaStreamId), /* Proxy Index */ 0)
249 Вызывает MediaTrack->SetDisplayName(LOCTEXT("MediaTrack", "Media Track"))
251 Вызывает MediaTrack->AddSection(*MediaSection)
253 Возвращает true
```

<a id="sym-257725"></a>

## FMediaStreamEditorSequencerLibrary::GetLevelSequence

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.h, строка 12 · prototype

```
ULevelSequence * FMediaStreamEditorSequencerLibrary::GetLevelSequence()
```

[Разбор связанной реализации](symbols-0258.md#sym-257721)

<a id="sym-257726"></a>

## FMediaStreamEditorSequencerLibrary::HasTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.h, строка 14 · prototype

```
bool FMediaStreamEditorSequencerLibrary::HasTrack(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257722)

<a id="sym-257727"></a>

## FMediaStreamEditorSequencerLibrary::CanAddTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.h, строка 16 · prototype

```
bool FMediaStreamEditorSequencerLibrary::CanAddTrack(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257723)

<a id="sym-257728"></a>

## FMediaStreamEditorSequencerLibrary::AddTrack

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorSequencerLibrary.h, строка 18 · prototype

```
bool FMediaStreamEditorSequencerLibrary::AddTrack(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257724)

<a id="sym-257729"></a>

## FMediaStreamEditorStyle::FMediaStreamEditorStyle

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorStyle.cpp, строка 21 · function

```
FMediaStreamEditorStyle::FMediaStreamEditorStyle()
```

AST · строки 21–86

```
22 Инициализирует — : FSlateStyleSet("MediaStreamEditorStyle")
24 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
25 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
26 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
27 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
28 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
30 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME))
32   Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
35   Вызывает Set("ClassIcon.MediaStream", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaStream"), Icon16x16))
36   Вызывает Set("ClassThumbnail.MediaStream", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaStream"), Icon64x64))
37   Вызывает Set("ClassIcon.MediaStreamActor", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaStream"), Icon16x16))
38   Вызывает Set("ClassThumbnail.MediaStreamActor", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaStream"), Icon64x64))
39   Вызывает Set("ClassIcon.MediaStreamComponent", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaStream"), Icon16x16))
40   Вызывает Set("ClassThumbnail.MediaStreamComponent", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaStream"), Icon64x64))
43 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/MediaPlayerEditor/Content"))
46 Вызывает Set("MediaStreamEditor.CloseMedia", new IMAGE_BRUSH("icon_eject_40x", Icon40x40))
47 Вызывает Set("MediaStreamEditor.CloseMedia.Small", new IMAGE_BRUSH("icon_eject_40x", Icon20x20))
48 Вызывает Set("MediaStreamEditor.ForwardMedia", new IMAGE_BRUSH("icon_rewind_40x", Icon40x40))
49 Вызывает Set("MediaStreamEditor.ForwardMedia.Small", new IMAGE_BRUSH("icon_rewind_40x", Icon20x20))
50 Вызывает Set("MediaStreamEditor.NextMedia", new IMAGE_BRUSH("icon_step_40x", Icon40x40))
51 Вызывает Set("MediaStreamEditor.NextMedia.Small", new IMAGE_BRUSH("icon_step_40x", Icon20x20))
52 Вызывает Set("MediaStreamEditor.OpenMedia", new IMAGE_BRUSH("icon_open_40x", Icon40x40))
53 Вызывает Set("MediaStreamEditor.OpenMedia.Small", new IMAGE_BRUSH("icon_open_40x", Icon20x20))
54 Вызывает Set("MediaStreamEditor.PauseMedia", new IMAGE_BRUSH("icon_pause_40x", Icon40x40))
55 Вызывает Set("MediaStreamEditor.PauseMedia.Small", new IMAGE_BRUSH("icon_pause_40x", Icon20x20))
56 Вызывает Set("MediaStreamEditor.PlayMedia", new IMAGE_BRUSH("icon_play_40x", Icon40x40))
57 Вызывает Set("MediaStreamEditor.PlayMedia.Small", new IMAGE_BRUSH("icon_play_40x", Icon20x20))
58 Вызывает Set("MediaStreamEditor.PreviousMedia", new IMAGE_BRUSH("icon_step_back_40x", Icon40x40))
59 Вызывает Set("MediaStreamEditor.PreviousMedia.Small", new IMAGE_BRUSH("icon_step_back_40x", Icon20x20))
60 Вызывает Set("MediaStreamEditor.ReverseMedia", new IMAGE_BRUSH("icon_reverse_40x", Icon40x40))
61 Вызывает Set("MediaStreamEditor.ReverseMedia.Small", new IMAGE_BRUSH("icon_reverse_40x", Icon20x20))
62 Вызывает Set("MediaStreamEditor.RewindMedia", new IMAGE_BRUSH("icon_rewind_40x", Icon40x40))
63 Вызывает Set("MediaStreamEditor.RewindMedia.Small", new IMAGE_BRUSH("icon_rewind_40x", Icon20x20))
64 Вызывает Set("MediaStreamEditor.StopMedia", new IMAGE_BRUSH("icon_stop_40x", Icon40x40))
65 Вызывает Set("MediaStreamEditor.StopMedia.Small", new IMAGE_BRUSH("icon_stop_40x", Icon20x20))
68 Вызывает Set("MediaPlayerEditor.Scrubber", FSliderStyle() .SetNormalBarImage(FSlateColorBrush(FColor::White)) .SetDisabledBarImage(FSlateColorBrush(FLinearColor::Gray)) .SetNormalThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetHoveredThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetDisabledThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetBarThickness(2.0f) )
77 Вызывает Set("MediaButtons", FButtonStyle(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Animation.PlayControlsButton")) .SetNormal(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f), 3.f, FVector2D(20.f))) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(0.1f, 0.1f, 0.1f, 0.5f), 3.f, FVector2D(20.f))) .SetNormalPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .SetPressedPadding(FMargin(2.f, 2.f, 2.f, 2.f)))
85 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-257730"></a>

## FMediaStreamEditorStyle::~FMediaStreamEditorStyle

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorStyle.cpp, строка 88 · function

```
FMediaStreamEditorStyle::~FMediaStreamEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-257731"></a>

## FMediaStreamEditorStyle::FMediaStreamEditorStyle

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorStyle.h, строка 14 · prototype

```
FMediaStreamEditorStyle::FMediaStreamEditorStyle()
```

[Разбор связанной реализации](symbols-0258.md#sym-257729)

Комментарий исходника

```
Default constructor.
```

<a id="sym-257732"></a>

## FMediaStreamEditorStyle::~FMediaStreamEditorStyle

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorStyle.h, строка 17 · prototype

```
FMediaStreamEditorStyle::~FMediaStreamEditorStyle()
```

[Разбор связанной реализации](symbols-0258.md#sym-257730)

Комментарий исходника

```
Destructor.
```

<a id="sym-257733"></a>

## FMediaStreamEditorStyle::Get

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamEditorStyle.h, строка 19 · function

```
TSharedRef<FMediaStreamEditorStyle> FMediaStreamEditorStyle::Get()
```

AST · строки 19–29

```
21 Объявляет — static TSharedPtr<FMediaStreamEditorStyle> Singleton;
23 Если (!Singleton.IsValid())
25   Записывает в Singleton значение MakeShareable(new FMediaStreamEditorStyle)
28 Возвращает Singleton.ToSharedRef()
```

<a id="sym-257734"></a>

## FMediaStreamObjectSchema::GetParentObject

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.cpp, строка 10 · function

```
UObject * FMediaStreamObjectSchema::GetParentObject(UObject * InObject) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 10–28

```
27 Возвращает nullptr
```

<a id="sym-257735"></a>

## FMediaStreamObjectSchema::GetRelevancy

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.cpp, строка 30 · function

```
UE::Sequencer::FObjectSchemaRelevancy FMediaStreamObjectSchema::GetRelevancy(const UObject * InObject) const
```

AST · строки 30–38

```
32 Если (InObject && InObject->IsA<UMediaStream>())
34   Возвращает UMediaStream::StaticClass()
37 Возвращает UE::Sequencer::FObjectSchemaRelevancy()
```

<a id="sym-257736"></a>

## FMediaStreamObjectSchema::ExtendObjectBindingMenu

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.cpp, строка 40 · function

```
TSharedPtr<FExtender> FMediaStreamObjectSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<ISequencer> InSequencerWeak,TConstArrayView<UObject * > InContextSensitiveObjects) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–45

```
44 Возвращает nullptr
```

<a id="sym-257737"></a>

## FMediaStreamObjectSchema::GetPrettyName

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.cpp, строка 47 · function

```
FText FMediaStreamObjectSchema::GetPrettyName(const UObject * InObject) const
```

Возвращает результат LOCTEXT с аргументами "Media", "Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("Media", "Media")
```

<a id="sym-257738"></a>

## FMediaStreamObjectSchema::GetParentObject

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.h, строка 11 · prototype

```
UObject * FMediaStreamObjectSchema::GetParentObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257734)

Комментарий исходника

```
~ Begin IObjectSchema
```

<a id="sym-257739"></a>

## FMediaStreamObjectSchema::GetRelevancy

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.h, строка 12 · prototype

```
UE::Sequencer::FObjectSchemaRelevancy FMediaStreamObjectSchema::GetRelevancy(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257735)

<a id="sym-257740"></a>

## FMediaStreamObjectSchema::ExtendObjectBindingMenu

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.h, строка 13 · prototype

```
TSharedPtr<FExtender> FMediaStreamObjectSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<ISequencer> InSequencerWeak,TConstArrayView<UObject * > InContextSensitiveObjects) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257736)

<a id="sym-257741"></a>

## FMediaStreamObjectSchema::GetPrettyName

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamObjectSchema.h, строка 14 · prototype

```
FText FMediaStreamObjectSchema::GetPrettyName(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257737)

<a id="sym-257742"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::GenerateSourceSchemeRows

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamWidgets.cpp, строка 14 · function

```
IMediaStreamSchemeHandler::FCustomWidgets UE::MediaStreamEditor::FMediaStreamWidgets::GenerateSourceSchemeRows(UMediaStream * InMediaStream)
```

AST · строки 14–17

```
16 Возвращает FMediaStreamSourceCustomization().Customize(InMediaStream)
```

<a id="sym-257743"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::CreateTextureDetailsWidget

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamWidgets.cpp, строка 19 · function

```
TSharedRef<SWidget> UE::MediaStreamEditor::FMediaStreamWidgets::CreateTextureDetailsWidget(UMediaStream * InMediaStream)
```

Возвращает результат SNew с аргументами SMediaStreamMediaDetails, InMediaStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает SNew(SMediaStreamMediaDetails, InMediaStream)
```

<a id="sym-257744"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::CreateTrackWidget

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamWidgets.cpp, строка 24 · function

```
TSharedRef<SWidget> UE::MediaStreamEditor::FMediaStreamWidgets::CreateTrackWidget(const TArray<UMediaStream * > & InMediaStreams)
```

Возвращает результат SNew с аргументами SMediaStreamMediaTrack, InMediaStreams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает SNew(SMediaStreamMediaTrack, InMediaStreams)
```

<a id="sym-257745"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::CreateControlsWidget

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Private/MediaStreamWidgets.cpp, строка 29 · function

```
TSharedRef<SWidget> UE::MediaStreamEditor::FMediaStreamWidgets::CreateControlsWidget(const TArray<UMediaStream * > & InMediaStreams)
```

Возвращает результат SNew с аргументами SMediaStreamPlaybackControls, InMediaStreams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает SNew(SMediaStreamPlaybackControls, InMediaStreams)
```

<a id="sym-257746"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::GenerateSourceSchemeRows

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Public/MediaStreamWidgets.h, строка 20 · prototype

```
IMediaStreamSchemeHandler::FCustomWidgets UE::MediaStreamEditor::FMediaStreamWidgets::GenerateSourceSchemeRows(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0258.md#sym-257742)

Комментарий исходника

```
Generates custom widgets for source scheme types.
```

<a id="sym-257747"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::CreateTextureDetailsWidget

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Public/MediaStreamWidgets.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::MediaStreamEditor::FMediaStreamWidgets::CreateTextureDetailsWidget(UMediaStream * InMediaStreams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257743)

Комментарий исходника

```
Creates a widget representing the details of the owned Media Texture.
```

<a id="sym-257748"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::CreateTrackWidget

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Public/MediaStreamWidgets.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::MediaStreamEditor::FMediaStreamWidgets::CreateTrackWidget(const TArray<UMediaStream * > & InMediaStreams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257744)

Комментарий исходника

```
Creates a widget allowing the user to scrub the media.
```

<a id="sym-257749"></a>

## UE::MediaStreamEditor::FMediaStreamWidgets::CreateControlsWidget

Plugins/Experimental/MediaStream/Source/MediaStreamEditor/Public/MediaStreamWidgets.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::MediaStreamEditor::FMediaStreamWidgets::CreateControlsWidget(const TArray<UMediaStream * > & InMediaStreams)
```

[Разбор связанной реализации](symbols-0258.md#sym-257745)

Комментарий исходника

```
Creates a widget allowing the user to control the media playback.
If providing multiple media streams, the first should be the one that can have tracks.
```

<a id="sym-257750"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 54 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogApproximateActors,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-257751"></a>

## CapturePhotoSet

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 78 · function

```
TUniquePtr<FSceneCapturePhotoSet> CapturePhotoSet(const IGeometryProcessing_ApproximateActors::FInput & Input,const IGeometryProcessing_ApproximateActors::FOptions & Options)
```

AST · строки 78–137

```
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Captures)
85 Объявляет — double FieldOfView = Options.FieldOfViewDegrees;
86 Объявляет — double NearPlaneDist = Options.NearPlaneDist;
88 Объявляет — FImageDimensions CaptureDimensions(Options.RenderCaptureImageSize, Options.RenderCaptureImageSize);
90 Объявляет — TUniquePtr<FSceneCapturePhotoSet> SceneCapture = MakeUnique<FSceneCapturePhotoSet>();
93 Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::BaseColor, Options.bBakeBaseColor)
94 Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::WorldNormal, Options.bBakeNormalMap)
95 Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Emissive, Options.bBakeEmissive)
97 Объявляет — bool bMetallic = Options.bBakeMetallic;
98 Объявляет — bool bRoughness = Options.bBakeRoughness;
99 Объявляет — bool bSpecular = Options.bBakeSpecular;
100 Если (Options.bUsePackedMRS && (bMetallic || bRoughness || bSpecular ) )
102   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::CombinedMRS, true)
103   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Roughness, false)
104   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Metallic, false)
105   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Specular, false)
107 Иначе
109   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::CombinedMRS, false)
110   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Roughness, bRoughness)
111   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Metallic, bMetallic)
112   Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Specular, bSpecular)
116 Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::Opacity, false)
117 Вызывает SceneCapture->SetCaptureTypeEnabled(ERenderCaptureType::SubsurfaceColor, false)
119 Объявляет — UWorld* World = Input.Actors.IsEmpty() ? (Input.Components.IsEmpty() ? nullptr : Input.Components[0]->GetWorld()) : Input.Actors[0]->GetWorld();
121 Вызывает SceneCapture->SetCaptureSceneActorsAndComponents(World, Input.Actors, Input.Components)
123 Объявляет — const TArray<FSpatialPhotoParams> SpatialParams = ComputeStandardExteriorSpatialPhotoParameters( World, Input.Actors, Input.Components, CaptureDimensions, FieldOfView, NearPlaneDist, true, true, true, true, true);
132 Вызывает SceneCapture->SetSpatialPhotoParams(SpatialParams)
134 Вызывает SceneCapture->Compute()
136 Возвращает SceneCapture
```

<a id="sym-257752"></a>

## BakeTexturesFromPhotoCapture

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 139 · function

```
void BakeTexturesFromPhotoCapture(TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const IGeometryProcessing_ApproximateActors::FOptions & Options,FGeneratedResultTextures & GeneratedTextures,const FDynamicMesh3 * WorldTargetMesh,const FMeshTangentsd * MeshTangents)
```

AST · строки 139–394

```
147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures)
149 Объявляет — int32 UVLayer = 0;
150 Объявляет — int32 Supersample = FMath::Max(1, Options.AntiAliasMultiSampling);
151 Если ( (Options.TextureImageSize * Supersample) > 16384)
153   Вызывает UE_LOGF(LogApproximateActors, Warning, "Ignoring requested supersampling rate %d because it would require image buffers with resolution %d, please try lower value.", Supersample, Options.TextureImageSize * Supersample)
154   Записывает в Supersample значение 1
157 Объявляет — FImageDimensions OutputDimensions(Options.TextureImageSize*Supersample, Options.TextureImageSize*Supersample);
160 Объявляет — FScopedSlowTask Progress(8.f, LOCTEXT("BakingTextures", "Baking Textures..."));
161 Вызывает Progress.MakeDialog(true)
163 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("BakingSetup", "Setup..."))
165 Объявляет — FDynamicMeshAABBTree3 Spatial(WorldTargetMesh, true);
167 Объявляет — FMeshImageBakingCache TempBakeCache;
169 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_MakeCache)
170 Вызывает TempBakeCache.SetDetailMesh(WorldTargetMesh, &Spatial)
171 Вызывает TempBakeCache.SetBakeTargetMesh(WorldTargetMesh)
172 Вызывает TempBakeCache.SetDimensions(OutputDimensions)
173 Вызывает TempBakeCache.SetUVLayer(UVLayer)
174 Вызывает TempBakeCache.SetThickness(0.1)
175 Вызывает TempBakeCache.SetCorrespondenceStrategy(FMeshImageBakingCache::ECorrespondenceStrategy::Identity)
176 Вызывает TempBakeCache.ValidateCache()
179 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("BakingBaseColor", "Baking Base Color..."))
181 Объявляет — FAxisAlignedBox3d TargetBounds = WorldTargetMesh->GetBounds();
182 Объявляет — double RayOffsetHackDist = (double)(100.0f * FMathf::ZeroTolerance * TargetBounds.MinDim() );
184 Объявляет — auto VisibilityFunction = [&Spatial, RayOffsetHackDist](const FVector3d& SurfPos, const FVector3d& ImagePosWorld) { FVector3d RayDir = ImagePosWorld - SurfPos; double Dist = Normalize(RayDir); FVector3d RayOrigin = SurfPos + RayOffsetHackDist * RayDir; int32 HitTID = Spatial.FindNearestHitTriangle(FRay3d(RayOrigin, RayDir), IMeshSpatial::FQueryOptions(Dist)); return (HitTID == IndexConstants::InvalidID); };
193 Объявляет — auto GetNumDownsampleSteps = [&](int32 TargetImageSize) { return (Options.TextureImageSize / TargetImageSize) * Supersample; };
198 Объявляет — FSceneCapturePhotoSet::FSceneSample DefaultSample;
199 Объявляет — FVector4f InvalidColor(0, -1, 0, 1);
200 Записывает в DefaultSample.BaseColor значение FVector3f(InvalidColor.X, InvalidColor.Y, InvalidColor.Z)
202 Объявляет — FMeshGenericWorldPositionColorBaker BaseColorBaker;
203 Вызывает BaseColorBaker.SetCache(&TempBakeCache)
204 Записывает в BaseColorBaker.ColorSampleFunction значение [&](FVector3d Position, FVector3d Normal) { FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample; SceneCapture->ComputeSample(FRenderCaptureTypeFlags::BaseColor(), Position, Normal, VisibilityFunction, Sample); return Sample.GetValue4f(ERenderCaptureType::BaseColor); }
211 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_BakeColor)
212 Вызывает BaseColorBaker.Bake()
216 Объявляет — TArray<FVector2i> MissingPixels;
217 Объявляет — TUniquePtr<TImageBuilder<FVector4f>> ColorImage = BaseColorBaker.TakeResult();
218 Объявляет — TMarchingPixelInfill<FVector4f> Infill;
221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_ComputeInfill)
222 Вызывает TempBakeCache.FindSamplingHoles([&](const FVector2i& Coords) { return ColorImage->GetPixel(Coords) == InvalidColor; }, MissingPixels)
228 Вызывает Infill.ComputeInfill(*ColorImage, MissingPixels, InvalidColor, [](FVector4f SumValue, int32 Count) { float InvSum = (Count == 0) ? 1.0f : (1.0f / Count); return FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f); })
236 Объявляет — int32 BaseColorDownsampleSteps = GetNumDownsampleSteps(Options.CustomTextureSizeBaseColor);
237 Если (BaseColorDownsampleSteps > 1)
239   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_Downsample)
240   Объявляет — TImageBuilder<FVector4f> Downsampled = ColorImage->FastDownsample(BaseColorDownsampleSteps, FVector4f::Zero(), [](FVector4f V, int N) { return V / (float)N; });
241   Записывает в *ColorImage значение MoveTemp(Downsampled)
245 Объявляет — auto ProcessChannelFunc = [&](ERenderCaptureType CaptureType, int32 CaptureTextureSize) { FVector4f DefaultValue(0, 0, 0, 0); FMeshGenericWorldPositionColorBaker ChannelBaker; ChannelBaker.SetCache(&TempBakeCache); ChannelBaker.ColorSampleFunction = [&](FVector3d Position, FVector3d Normal) { FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample; SceneCapture->ComputeSample(FRenderCaptureTypeFlags::Single(CaptureType), Position, Normal, VisibilityFunction, Sample); return Sample.GetValue4f(CaptureType); }; ChannelBaker.Bake(); TUniquePtr<TImageBuilder<FVector4f>> Image = ChannelBaker.TakeResult(); Infill.ApplyInfill(*Image, [](FVector4f SumValue, int32 Count) { float InvSum = (Count == 0) ? 1.0f : (1.0f / Count); return FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f); }); int32 DownsampleSteps = GetNumDownsampleSteps(CaptureTextureSize); if (DownsampleSteps > 1) { TImageBuilder<FVector4f> Downsampled = Image->FastDownsample(DownsampleSteps, FVector4f::Zero(), [](FVector4f V, int N) { return V / (float)N; }); *Image = MoveTemp(Downsampled); } return MoveTemp(Image); };
274 Объявляет — bool bMetallic = Options.bBakeMetallic;
275 Объявляет — bool bRoughness = Options.bBakeRoughness;
276 Объявляет — bool bSpecular = Options.bBakeSpecular;
277 Объявляет — TUniquePtr<TImageBuilder<FVector4f>> RoughnessImage, MetallicImage, SpecularImage, PackedMRSImage, EmissiveImage;
279 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_OtherChannels)
281 Если (Options.bUsePackedMRS && (bMetallic || bRoughness || bSpecular))
283   Объявляет — int32 MRSTextureSize = FMath::Max(Options.CustomTextureSizeRoughness, FMath::Max(Options.CustomTextureSizeMetallic, Options.CustomTextureSizeSpecular));
284   Записывает в PackedMRSImage значение ProcessChannelFunc(ERenderCaptureType::CombinedMRS, MRSTextureSize)
286 Иначе
288   Если (bRoughness)
290     Записывает в RoughnessImage значение ProcessChannelFunc(ERenderCaptureType::Roughness, Options.CustomTextureSizeRoughness)
292   Если (bMetallic)
294     Записывает в MetallicImage значение ProcessChannelFunc(ERenderCaptureType::Metallic, Options.CustomTextureSizeMetallic)
296   Если (bSpecular)
298     Записывает в SpecularImage значение ProcessChannelFunc(ERenderCaptureType::Specular, Options.CustomTextureSizeSpecular)
302 Если (Options.bBakeEmissive)
304   Записывает в EmissiveImage значение ProcessChannelFunc(ERenderCaptureType::Emissive, Options.CustomTextureSizeEmissive)
310 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("BakingNormals", "Baking Normals..."))
312 Объявляет — TUniquePtr<TImageBuilder<FVector3f>> NormalImage;
313 Если (Options.bBakeNormalMap)
315   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_NormalMapBake)
319   Объявляет — FVector4f DefaultNormalValue(0, 0, 1, 1);
320   Объявляет — FMeshGenericWorldPositionNormalBaker NormalMapBaker;
321   Вызывает NormalMapBaker.SetCache(&TempBakeCache)
322   Записывает в NormalMapBaker.BaseMeshTangents значение MeshTangents
323   Записывает в NormalMapBaker.NormalSampleFunction значение [&](FVector3d Position, FVector3d Normal) { FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample; SceneCapture->ComputeSample(FRenderCaptureTypeFlags::WorldNormal(), Position, Normal, VisibilityFunction, Sample); FVector3f NormalColor = Sample.WorldNormal; float x = (NormalColor.X - 0.5f) * 2.0f; float y = (NormalColor.Y - 0.5f) * 2.0f; float z = (NormalColor.Z - 0.5f) * 2.0f; return FVector3f(x, y, z); }
334   Вызывает NormalMapBaker.Bake()
335   Записывает в NormalImage значение NormalMapBaker.TakeResult()
337   Объявляет — int32 NormalMapDownsampleSteps = GetNumDownsampleSteps(Options.CustomTextureSizeNormalMap);
338   Если (NormalMapDownsampleSteps > 1)
340     Объявляет — TImageBuilder<FVector3f> Downsampled = NormalImage->FastDownsample(NormalMapDownsampleSteps, FVector3f::Zero(), [](FVector3f V, int N) { return V / (float)N; });
341     Записывает в *NormalImage значение MoveTemp(Downsampled)
346 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("BuildingTextures", "Building Textures..."))
348 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Textures_BuildTextures)
350 Объявляет — FScopedSlowTask BuildTexProgress(6.f, LOCTEXT("BuildingTextures", "Building Textures..."));
351 Вызывает BuildTexProgress.MakeDialog(true)
352 Если (Options.bBakeBaseColor && ColorImage.IsValid())
354   Вызывает BuildTexProgress.EnterProgressFrame(1.f)
355   Записывает в GeneratedTextures.BaseColorMap значение FTexture2DBuilder::BuildTextureFromImage(*ColorImage, FTexture2DBuilder::ETextureType::Color, true, false)
357 Если (Options.bBakeEmissive && EmissiveImage.IsValid())
359   Вызывает BuildTexProgress.EnterProgressFrame(1.f)
360   Записывает в GeneratedTextures.EmissiveMap значение FTexture2DBuilder::BuildTextureFromImage(*EmissiveImage, FTexture2DBuilder::ETextureType::EmissiveHDR, false, false)
361   Записывает в GeneratedTextures.EmissiveMap->CompressionSettings значение TC_HDR_Compressed
363 Если (Options.bBakeNormalMap && NormalImage.IsValid())
365   Вызывает BuildTexProgress.EnterProgressFrame(1.f)
366   Записывает в GeneratedTextures.NormalMap значение FTexture2DBuilder::BuildTextureFromImage(*NormalImage, FTexture2DBuilder::ETextureType::NormalMap, false, false)
369 Если ( (bRoughness || bMetallic || bSpecular) && PackedMRSImage.IsValid())
371   Вызывает BuildTexProgress.EnterProgressFrame(1.f)
372   Записывает в GeneratedTextures.PackedMRSMap значение FTexture2DBuilder::BuildTextureFromImage(*PackedMRSImage, FTexture2DBuilder::ETextureType::ColorLinear, false, false)
375 Иначе
377   Если (bRoughness && RoughnessImage.IsValid())
379     Вызывает BuildTexProgress.EnterProgressFrame(1.f)
380     Записывает в GeneratedTextures.RoughnessMap значение FTexture2DBuilder::BuildTextureFromImage(*RoughnessImage, FTexture2DBuilder::ETextureType::Roughness, false, false)
382   Если (bMetallic && MetallicImage.IsValid())
384     Вызывает BuildTexProgress.EnterProgressFrame(1.f)
385     Записывает в GeneratedTextures.MetallicMap значение FTexture2DBuilder::BuildTextureFromImage(*MetallicImage, FTexture2DBuilder::ETextureType::Metallic, false, false)
387   Если (bSpecular && SpecularImage.IsValid())
389     Вызывает BuildTexProgress.EnterProgressFrame(1.f)
390     Записывает в GeneratedTextures.SpecularMap значение FTexture2DBuilder::BuildTextureFromImage(*SpecularImage, FTexture2DBuilder::ETextureType::Specular, false, false)
```

<a id="sym-257753"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040102

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 185 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040102(const FVector3d& SurfPos, const FVector3d& ImagePosWorld)
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [&Spatial, RayOffsetHackDist]
186 Объявляет — FVector3d RayDir = ImagePosWorld - SurfPos;
187 Объявляет — double Dist = Normalize(RayDir);
188 Объявляет — FVector3d RayOrigin = SurfPos + RayOffsetHackDist * RayDir;
189 Объявляет — int32 HitTID = Spatial.FindNearestHitTriangle(FRay3d(RayOrigin, RayDir), IMeshSpatial::FQueryOptions(Dist));
190 Возвращает (HitTID == IndexConstants::InvalidID)
```

<a id="sym-257754"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040202

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 194 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040202(int32 TargetImageSize)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [&]
195 Возвращает (Options.TextureImageSize / TargetImageSize) * Supersample
```

<a id="sym-257755"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040302

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 204 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040302(FVector3d Position, FVector3d Normal)
```

Лямбда AST · строки 204–209

```
204 Захват лямбды — [&]
205 Объявляет — FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample;
206 Вызывает SceneCapture->ComputeSample(FRenderCaptureTypeFlags::BaseColor(), Position, Normal, VisibilityFunction, Sample)
208 Возвращает Sample.GetValue4f(ERenderCaptureType::BaseColor)
```

<a id="sym-257756"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040402

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 223 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040402(const FVector2i& Coords)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [&]
224 Возвращает ColorImage->GetPixel(Coords) == InvalidColor
```

<a id="sym-257757"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040502

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 229 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040502(FVector4f SumValue, int32 Count)
```

Лямбда AST · строки 229–232

```
229 Захват лямбды — []
230 Объявляет — float InvSum = (Count == 0) ? 1.0f : (1.0f / Count);
231 Возвращает FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f)
```

<a id="sym-257758"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040602

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 240 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040602(FVector4f V, int N)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — []
240 Возвращает V / (float)N
```

<a id="sym-257759"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040702

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 246 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040702(ERenderCaptureType CaptureType, int32 CaptureTextureSize)
```

Лямбда AST · строки 246–272

```
245 Захват лямбды — [&]
247 Объявляет — FVector4f DefaultValue(0, 0, 0, 0);
248 Объявляет — FMeshGenericWorldPositionColorBaker ChannelBaker;
249 Вызывает ChannelBaker.SetCache(&TempBakeCache)
250 Записывает в ChannelBaker.ColorSampleFunction значение [&](FVector3d Position, FVector3d Normal) { FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample; SceneCapture->ComputeSample(FRenderCaptureTypeFlags::Single(CaptureType), Position, Normal, VisibilityFunction, Sample); return Sample.GetValue4f(CaptureType); }
255 Вызывает ChannelBaker.Bake()
256 Объявляет — TUniquePtr<TImageBuilder<FVector4f>> Image = ChannelBaker.TakeResult();
258 Вызывает Infill.ApplyInfill(*Image, [](FVector4f SumValue, int32 Count) { float InvSum = (Count == 0) ? 1.0f : (1.0f / Count); return FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f); })
264 Объявляет — int32 DownsampleSteps = GetNumDownsampleSteps(CaptureTextureSize);
265 Если (DownsampleSteps > 1)
267   Объявляет — TImageBuilder<FVector4f> Downsampled = Image->FastDownsample(DownsampleSteps, FVector4f::Zero(), [](FVector4f V, int N) { return V / (float)N; });
268   Записывает в *Image значение MoveTemp(Downsampled)
271 Возвращает MoveTemp(Image)
```

<a id="sym-257760"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040702::__anon99dde9040802

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 250 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040702::__anon99dde9040802(FVector3d Position, FVector3d Normal)
```

Лямбда AST · строки 250–254

```
250 Захват лямбды — [&]
251 Объявляет — FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample;
252 Вызывает SceneCapture->ComputeSample(FRenderCaptureTypeFlags::Single(CaptureType), Position, Normal, VisibilityFunction, Sample)
253 Возвращает Sample.GetValue4f(CaptureType)
```

<a id="sym-257761"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040702::__anon99dde9040902

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 259 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040702::__anon99dde9040902(FVector4f SumValue, int32 Count)
```

Лямбда AST · строки 259–262

```
259 Захват лямбды — []
260 Объявляет — float InvSum = (Count == 0) ? 1.0f : (1.0f / Count);
261 Возвращает FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f)
```

<a id="sym-257762"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040702::__anon99dde9040a02

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 267 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040702::__anon99dde9040a02(FVector4f V, int N)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — []
267 Возвращает V / (float)N
```

<a id="sym-257763"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040b02

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 323 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040b02(FVector3d Position, FVector3d Normal)
```

Лямбда AST · строки 323–332

```
323 Захват лямбды — [&]
324 Объявляет — FSceneCapturePhotoSet::FSceneSample Sample = DefaultSample;
325 Вызывает SceneCapture->ComputeSample(FRenderCaptureTypeFlags::WorldNormal(), Position, Normal, VisibilityFunction, Sample)
327 Объявляет — FVector3f NormalColor = Sample.WorldNormal;
328 Объявляет — float x = (NormalColor.X - 0.5f) * 2.0f;
329 Объявляет — float y = (NormalColor.Y - 0.5f) * 2.0f;
330 Объявляет — float z = (NormalColor.Z - 0.5f) * 2.0f;
331 Возвращает FVector3f(x, y, z)
```

<a id="sym-257764"></a>

## BakeTexturesFromPhotoCapture::__anon99dde9040c02

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 340 · function

```
BakeTexturesFromPhotoCapture::__anon99dde9040c02(FVector3f V, int N)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Возвращает V / (float)N
```

<a id="sym-257765"></a>

## GenerateApproximationMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 408 · function

```
TSharedPtr<FApproximationMeshData> GenerateApproximationMesh(TUniquePtr<FMeshSceneAdapter> Scene,const IGeometryProcessing_ApproximateActors::FOptions & Options,double ApproxAccuracy)
```

AST · строки 408–878

```
414 Объявляет — FScopedSlowTask Progress(8.f, LOCTEXT("Generating Mesh", "Generating Mesh.."));
415 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Collect Seed Points"))
417 Объявляет — TSharedPtr<FApproximationMeshData> Result = MakeShared<FApproximationMeshData>();
420 Объявляет — TArray<FVector3d> SeedPoints;
422 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_SeedPoints)
423 Вызывает Scene->CollectMeshSeedPoints(SeedPoints)
425 Объявляет — FAxisAlignedBox3d SceneBounds = Scene->GetBoundingBox();
428 Объявляет — float WorldBoundsSize = SceneBounds.DiagonalLength();
429 Объявляет — int32 VoxelDimTarget = (int)(WorldBoundsSize / ApproxAccuracy) + 1;
430 Если (VoxelDimTarget < 64)
432   Записывает в VoxelDimTarget значение 64
436 Если (VoxelDimTarget > Options.ClampVoxelDimension)
438   Вызывает UE_LOGF(LogApproximateActors, Log, "very large voxel size %d clamped to %d", VoxelDimTarget, Options.ClampVoxelDimension)
439   Записывает в VoxelDimTarget значение Options.ClampVoxelDimension
443 Объявляет — FVector3d GroundPlaneOrigin = FVector3d::ZeroVector;
444 Объявляет — FPlane3d GroundClipPlane;
445 Объявляет — bool bHaveGroundClipPlane = false;
446 Если (Options.GroundPlanePolicy == IGeometryProcessing_ApproximateActors::EGroundPlanePolicy::FixedZHeightGroundPlane)
448   Записывает в GroundPlaneOrigin значение FVector3d(SceneBounds.Center().X, SceneBounds.Center().Y, Options.GroundPlaneZHeight)
449   Записывает в GroundClipPlane значение FPlane3d(FVector3d::UnitZ(), GroundPlaneOrigin)
450   Записывает в bHaveGroundClipPlane значение true
453 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("SolidifyMesh", "Approximating Mesh..."))
454 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Solidify"))
456 Объявляет — FDynamicMesh3 SolidMesh;
461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Solidify)
462 Объявляет — FWindingNumberBasedSolidify Solidify( [&Scene](const FVector3d& Position) { return Scene->FastWindingNumber(Position, true); }, SceneBounds, SeedPoints);
465 Вызывает Solidify.SetCellSizeAndExtendBounds(SceneBounds, 2.0 * ApproxAccuracy, VoxelDimTarget)
466 Записывает в Solidify.WindingThreshold значение Options.WindingThreshold
468 Записывает в SolidMesh значение FDynamicMesh3(&Solidify.Generate())
469 Вызывает SolidMesh.DiscardAttributes()
473 Если (SolidMesh.TriangleCount() == 0)
475   Вызывает UE_LOGF(LogApproximateActors, Warning, "Solidify mesh has no triangles - unable to generate mesh")
476   Записывает в Result->ResultCode значение IGeometryProcessing_ApproximateActors::EResultCode::MeshGenerationFailed
477   Возвращает Result
482 Объявляет — FDynamicMesh3* CurResultMesh = &SolidMesh;
484 Если (Options.bVerbose)
486   Вызывает UE_LOGF(LogApproximateActors, Log, "Solidify mesh has %d triangles", CurResultMesh->TriangleCount())
490 Вызывает Scene.Reset()
491 Вызывает SeedPoints.Empty()
493 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("ClosingMesh", "Topological Operations..."))
496 Объявляет — FDynamicMesh3 MorphologyMesh;
497 Если (Options.bApplyMorphology)
499   Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Morphology"))
501   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Morphology)
502   Объявляет — double MorphologyDistance = Options.MorphologyDistanceMeters * 100.0;
503   Объявляет — FAxisAlignedBox3d MorphologyBounds = CurResultMesh->GetBounds();
504   Объявляет — FDynamicMeshAABBTree3 MorphologyBVTree(CurResultMesh);
505   Объявляет — TImplicitMorphology<FDynamicMesh3> ImplicitMorphology;
506   Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Close
507   Записывает в ImplicitMorphology.Source значение CurResultMesh
508   Записывает в ImplicitMorphology.SourceSpatial значение &MorphologyBVTree
509   Вызывает ImplicitMorphology.SetCellSizesAndDistance(MorphologyBounds, MorphologyDistance, VoxelDimTarget, VoxelDimTarget)
510   Записывает в MorphologyMesh значение FDynamicMesh3(&ImplicitMorphology.Generate())
511   Вызывает MorphologyMesh.DiscardAttributes()
513   Записывает в CurResultMesh значение &MorphologyMesh
514   Записывает в SolidMesh значение FDynamicMesh3()
516   Если (Options.bVerbose)
518     Вызывает UE_LOGF(LogApproximateActors, Log, "Morphology mesh has %d triangles", CurResultMesh->TriangleCount())
525 Если (CurResultMesh == nullptr || CurResultMesh->TriangleCount() == 0)
527   Записывает в Result->ResultCode значение IGeometryProcessing_ApproximateActors::EResultCode::MeshGenerationFailed
528   Возвращает Result
531 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("SimplifyingMesh", "Simplifying Mesh..."))
532 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Simplify"))
534 Объявляет — FVolPresMeshSimplification Simplifier(CurResultMesh);
535 Записывает в Simplifier.ProjectionMode значение FVolPresMeshSimplification::ETargetProjectionMode::NoProjection
536 Записывает в Simplifier.DEBUG_CHECK_LEVEL значение 0
537 Записывает в Simplifier.bAllowSeamCollapse значение false
539 Объявляет — int32 BaseTargeTriCount = Options.FixedTriangleCount;
541 Объявляет — int32 BeforeCount = CurResultMesh->TriangleCount();
543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification)
544 Если (Options.MeshSimplificationPolicy == IGeometryProcessing_ApproximateActors::ESimplificationPolicy::TrianglesPerUnitSqMeter)
546   Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(*CurResultMesh);
547   Объявляет — double MeshAreaMeterSqr = VolArea.Y * 0.0001;
548   Объявляет — int32 AreaBaseTargetTriCount = MeshAreaMeterSqr * Options.SimplificationTargetMetric;
551   Если (Options.bEnableFastSimplifyPrePass && CurResultMesh->TriangleCount() > 10 * AreaBaseTargetTriCount)
553     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification_PrePass)
554     Вызывает Simplifier.FastCollapsePass(ApproxAccuracy, 10, false, 5 * AreaBaseTargetTriCount)
558   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification_Pass1)
559   Вызывает Simplifier.SimplifyToTriangleCount(AreaBaseTargetTriCount)
562 Иначе
562   Если (Options.MeshSimplificationPolicy == IGeometryProcessing_ApproximateActors::ESimplificationPolicy::GeometricTolerance)
564     Объявляет — double UseTargetTolerance = Options.SimplificationTargetMetric * 100.0;
567     Если (Options.bEnableFastSimplifyPrePass && CurResultMesh->TriangleCount() > 1000000)
569       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification_PrePass)
570       Вызывает Simplifier.FastCollapsePass(ApproxAccuracy, 10, false, 1000000)
576     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification_Pass1)
577     Вызывает Simplifier.SimplifyToTriangleCount(50000)
581     Объявляет — FColliderMesh Collider;
582     Вызывает Collider.Initialize(*CurResultMesh)
583     Объявляет — FColliderMeshProjectionTarget ColliderTarget(&Collider);
584     Вызывает Simplifier.SetProjectionTarget(&ColliderTarget)
586     Записывает в Simplifier.GeometricErrorConstraint значение FVolPresMeshSimplification::EGeometricErrorCriteria::PredictedPointToProjectionTarget
587     Записывает в Simplifier.GeometricErrorTolerance значение UseTargetTolerance
589     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification_Pass2)
590     Вызывает Simplifier.SimplifyToTriangleCount(8)
593   Иначе
596     Объявляет — int32 FastCollapseThresh = FMath::Max(1000000, 2 * BaseTargeTriCount);
597     Если (Options.bEnableFastSimplifyPrePass && CurResultMesh->TriangleCount() > FastCollapseThresh)
599       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Simplification_PrePass)
600       Вызывает Simplifier.FastCollapsePass(ApproxAccuracy, 10, false, FastCollapseThresh)
603     Вызывает Simplifier.SimplifyToTriangleCount(BaseTargeTriCount)
606 Объявляет — int32 AfterCount = CurResultMesh->TriangleCount();
607 Если (Options.bVerbose)
609   Вызывает UE_LOGF(LogApproximateActors, Log, "Simplified mesh from %d to %d triangles", BeforeCount, AfterCount)
614 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("RemoveHidden", "Removing Hidden Geometry..."))
615 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Remove Hidden"))
617 Если (Options.OcclusionPolicy == IGeometryProcessing_ApproximateActors::EOcclusionPolicy::VisibilityBased)
619   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Occlusion)
620   Объявляет — TRemoveOccludedTriangles<FDynamicMesh3> Remover(CurResultMesh);
621   Записывает в Remover.InsideMode значение EOcclusionCalculationMode::SimpleOcclusionTest
622   Записывает в Remover.TriangleSamplingMethod значение EOcclusionTriangleSampling::VerticesAndCentroids
623   Записывает в Remover.AddTriangleSamples значение 50
624   Записывает в Remover.AddRandomRays значение 50
625   Объявляет — FDynamicMeshAABBTree3 CurResultMeshSpatial(CurResultMesh, false);
627   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Occlusion_Spatial)
628   Вызывает CurResultMeshSpatial.Build()
631   Объявляет — TArray<FTransformSRT3d> NoTransforms;
632   Вызывает NoTransforms.Add(FTransformSRT3d::Identity())
633   Объявляет — TArray<FDynamicMeshAABBTree3*> Spatials;
634   Вызывает Spatials.Add(&CurResultMeshSpatial)
636   Объявляет — FAxisAlignedBox3d Bounds = CurResultMesh->GetBounds();
638   Объявляет — FDynamicMesh3 BasePlaneOccluderMesh;
639   Объявляет — FDynamicMeshAABBTree3 BasePlaneOccluderSpatial;
640   Если (Options.bAddDownwardFacesOccluder)
642     Объявляет — FRectangleMeshGenerator RectGen;
643     Записывает в RectGen.Origin значение Bounds.Center()
644     Записывает в RectGen.Origin.Z значение Bounds.Min.Z - 1.0
645     Записывает в RectGen.Normal значение FVector3f::UnitZ()
646     Записывает в RectGen.Width значение RectGen.Height = 10.0 * Bounds.MaxDim()
647     Вызывает BasePlaneOccluderMesh.Copy(&RectGen.Generate())
648     Вызывает BasePlaneOccluderSpatial.SetMesh(&BasePlaneOccluderMesh, true)
649     Вызывает NoTransforms.Add(FTransformSRT3d::Identity())
650     Вызывает Spatials.Add(&BasePlaneOccluderSpatial)
654   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Occlusion_Compute)
655   Вызывает Remover.Select(NoTransforms, Spatials, {}, NoTransforms)
657   Объявляет — int32 NumRemoved = 0;
658   Если (Remover.RemovedT.Num() > 0)
660     Объявляет — FMeshFaceSelection Selection(CurResultMesh);
662     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Occlusion_Clean)
663     Вызывает Selection.Select(Remover.RemovedT)
664     Вызывает Selection.ExpandToOneRingNeighbours(1)
665     Вызывает Selection.ContractBorderByOneRingNeighbours(2)
668     Если (Options.GroundPlaneClippingPolicy == IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::DiscardFullyHiddenFaces)
670       Если (bHaveGroundClipPlane)
672         Перебор — for (int32 tid : CurResultMesh->TriangleIndicesItr())
674           Объявляет — FVector3d A, B, C;
675           Вызывает CurResultMesh->GetTriVertices(tid, A, B, C)
676           Если (GroundClipPlane.WhichSide(A) <= 0 && GroundClipPlane.WhichSide(B) <= 0 && GroundClipPlane.WhichSide(C) <= 0)
678             Вызывает Selection.Select(tid)
682       Иначе
684         Вызывает UE_LOGF(LogApproximateActors, Warning, "DiscardFullyHiddenFaces Ground Plane Clipping Policy ignored because no Ground Clip Plane is set")
688     Объявляет — FDynamicMeshEditor Editor(CurResultMesh);
690     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Occlusion_Delete)
691     Объявляет — TArray SelectionArray(Selection.AsArray());
692     Записывает в NumRemoved значение SelectionArray.Num()
693     Вызывает Editor.RemoveTriangles(SelectionArray, true)
697   Если (Options.bVerbose)
699     Вызывает UE_LOGF(LogApproximateActors, Log, "Occlusion-Filtered mesh has %d triangles (removed %d)", CurResultMesh->TriangleCount(), NumRemoved)
704 Если (CurResultMesh->TriangleCount() == 0)
706   Записывает в Result->ResultCode значение IGeometryProcessing_ApproximateActors::EResultCode::MeshGenerationFailed
707   Возвращает Result
710 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Clip Ground"))
712 Если (Options.GroundPlaneClippingPolicy == IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::CutFaces || Options.GroundPlaneClippingPolicy == IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::CutFacesAndFill)
715   Если (bHaveGroundClipPlane)
717     Объявляет — FMeshPlaneCut PlaneCut(CurResultMesh, GroundPlaneOrigin, -GroundClipPlane.Normal);
718     Вызывает PlaneCut.Cut()
719     Если (Options.GroundPlaneClippingPolicy == IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::CutFacesAndFill)
721       Вызывает PlaneCut.HoleFill(ConstrainedDelaunayTriangulate<double>, true)
724   Иначе
726     Вызывает UE_LOGF(LogApproximateActors, Warning, "Ground Plane Cut/Fill Policy ignored because no Ground Clip Plane is set")
731 Если (CurResultMesh->TriangleCount() == 0)
733   Записывает в Result->ResultCode значение IGeometryProcessing_ApproximateActors::EResultCode::MeshGenerationFailed
734   Возвращает Result
737 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Normals and UVs"))
740 Вызывает CurResultMesh->EnableAttributes()
746 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Normals)
747 Если (Options.bCalculateHardNormals)
749   Вызывает FMeshNormals::InitializeOverlayTopologyFromOpeningAngle(CurResultMesh, CurResultMesh->Attributes()->PrimaryNormals(), Options.HardNormalsAngleDeg)
750   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(*CurResultMesh)
752 Иначе
754   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(CurResultMesh->Attributes()->PrimaryNormals())
759 Если (Options.BasePolicy == IGeometryProcessing_ApproximateActors::EApproximationPolicy::CollisionMesh)
761   Записывает в Result->ResultCode значение IGeometryProcessing_ApproximateActors::EResultCode::Success
762   Записывает в Result->bHaveMesh значение true
763   Записывает в Result->Mesh значение MoveTemp(*CurResultMesh)
764   Возвращает Result
767 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("ComputingUVs", "Computing UVs..."))
770 Объявляет — bool bHaveValidUVs = true;
771 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> UVInputMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>();
773 Вызывает UVInputMesh->CompactCopy(*CurResultMesh)
775 Объявляет — FParameterizeMeshOp ParameterizeMeshOp;
776 Записывает в ParameterizeMeshOp.Stretch значение Options.UVAtlasStretchTarget
779 Записывает в ParameterizeMeshOp.NumCharts значение 0
782 Записывает в ParameterizeMeshOp.InitialPatchCount значение Options.PatchBuilderInitialPatchCount
783 Записывает в ParameterizeMeshOp.bRespectInputGroups значение false
784 Записывает в ParameterizeMeshOp.PatchCurvatureAlignmentWeight значение Options.PatchBuilderCurvatureAlignment
785 Записывает в ParameterizeMeshOp.PatchMergingMetricThresh значение Options.PatchBuilderMergingThreshold
786 Записывает в ParameterizeMeshOp.PatchMergingAngleThresh значение Options.PatchBuilderMaxNormalDeviationDeg
787 Записывает в ParameterizeMeshOp.ExpMapNormalSmoothingSteps значение 5
788 Записывает в ParameterizeMeshOp.ExpMapNormalSmoothingAlpha значение 0.25
790 Записывает в ParameterizeMeshOp.InputMesh значение UVInputMesh
791 Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::XAtlas
792 Если (Options.UVPolicy == IGeometryProcessing_ApproximateActors::EUVGenerationPolicy::PreferUVAtlas)
794   Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::UVAtlas
796 Иначе
796   Если (Options.UVPolicy == IGeometryProcessing_ApproximateActors::EUVGenerationPolicy::PreferPatchBuilder)
798     Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::PatchBuilder
802 Объявляет — FProgressCancel UVProgressCancel;
804 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_GenerateUVs)
805 Вызывает ParameterizeMeshOp.CalculateResult(&UVProgressCancel)
808 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh;
810 Объявляет — FGeometryResult UVResultInfo = ParameterizeMeshOp.GetResultInfo();
811 Если (! UVResultInfo.HasResult())
813   Вызывает UE_LOGF(LogApproximateActors, Warning, "UV Auto-Generation Failed for target path %ls", *Options.BasePackagePath)
814   Записывает в bHaveValidUVs значение false
815   Записывает в FinalMesh значение MakeUnique<FDynamicMesh3>(MoveTemp(*UVInputMesh))
817 Иначе
819   Записывает в FinalMesh значение ParameterizeMeshOp.ExtractResult()
823 Если (!bHaveValidUVs)
825   Объявляет — FDynamicMeshUVEditor UVEditor(FinalMesh.Get(), 0, true);
826   Объявляет — TArray<int32> AllTriangles;
827   Перебор — for (int32 tid : FinalMesh->TriangleIndicesItr())
829     Вызывает AllTriangles.Add(tid)
831   Вызывает UVEditor.SetTriangleUVsFromBoxProjection(AllTriangles, [&](const FVector3d& P) { return P; }, FFrame3d(FinalMesh->GetBounds().Center()), FVector3d::One())
833   Записывает в bHaveValidUVs значение true
837 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("PackingUVs", "Packing UVs..."))
840 Если (bHaveValidUVs)
842   Объявляет — FDynamicMeshUVOverlay* RepackUVLayer = FinalMesh->Attributes()->PrimaryUV();
843   Вызывает RepackUVLayer->SplitBowties()
844   Объявляет — FDynamicMeshUVPacker Packer(RepackUVLayer);
845   Записывает в Packer.TextureResolution значение Options.TextureImageSize / 4
846   Записывает в Packer.GutterSize значение 1.0
847   Записывает в Packer.bAllowFlips значение false
849   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_PackUVs)
850   Объявляет — bool bPackingOK = Packer.StandardPack();
851   Если (!bPackingOK)
853     Вызывает UE_LOGF(LogApproximateActors, Warning, "UV Packing Failed for target path %ls", *Options.BasePackagePath)
858 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("ComputingTangents", "Computing Tangents..."))
860 Записывает в Result->ResultCode значение IGeometryProcessing_ApproximateActors::EResultCode::Success
861 Записывает в Result->bHaveMesh значение true
862 Записывает в Result->Mesh значение MoveTemp(*FinalMesh)
865 Записывает в Result->bHaveTangents значение true
866 Вызывает Result->Tangents.SetMesh(&Result->Mesh)
867 Объявляет — FComputeTangentsOptions TangentsOptions;
868 Записывает в TangentsOptions.bAveraged значение true
870 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Tangents)
871 Вызывает Result->Tangents.ComputeTriVertexTangents( Result->Mesh.Attributes()->PrimaryNormals(), Result->Mesh.Attributes()->PrimaryUV(), TangentsOptions)
877 Возвращает Result
```

<a id="sym-257766"></a>

## GenerateApproximationMesh::__anon99dde9040d02

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 463 · function

```
GenerateApproximationMesh::__anon99dde9040d02(const FVector3d& Position)
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — [&Scene]
463 Возвращает Scene->FastWindingNumber(Position, true)
```

<a id="sym-257767"></a>

## GenerateApproximationMesh::__anon99dde9040e02

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 831 · function

```
GenerateApproximationMesh::__anon99dde9040e02(const FVector3d& P)
```

Лямбда AST · строки 831–831

```
831 Захват лямбды — [&]
831 Возвращает P
```

<a id="sym-257768"></a>

## FApproximateActorsImpl::ConstructOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 880 · function

```
IGeometryProcessing_ApproximateActors::FOptions FApproximateActorsImpl::ConstructOptions(const FMeshApproximationSettings & UseSettings)
```

AST · строки 880–1047

```
885 Объявляет — FOptions Options;
887 Записывает в Options.BasePolicy значение (UseSettings.OutputType == EMeshApproximationType::MeshShapeOnly) ? IGeometryProcessing_ApproximateActors::EApproximationPolicy::CollisionMesh : IGeometryProcessing_ApproximateActors::EApproximationPolicy::MeshAndGeneratedMaterial
891 Записывает в Options.MeshDataLODPolicy значение (UseSettings.bUseRenderLODMeshes) ? EMeshDataSourceLODPolicy::LOD0RenderMeshes : EMeshDataSourceLODPolicy::LOD0SourceMeshes
894 Записывает в Options.WorldSpaceApproximationAccuracyMeters значение UseSettings.ApproximationAccuracy
896 Записывает в Options.bAutoThickenThinParts значение UseSettings.bAttemptAutoThickening
897 Записывает в Options.AutoThickenThicknessMeters значение UseSettings.TargetMinThicknessMultiplier * UseSettings.ApproximationAccuracy
898 Записывает в Options.bIgnoreTinyParts значение UseSettings.bIgnoreTinyParts
899 Записывает в Options.TinyPartMaxDimensionMeters значение UseSettings.TinyPartSizeMultiplier * UseSettings.ApproximationAccuracy
901 Записывает в Options.BaseCappingPolicy значение IGeometryProcessing_ApproximateActors::EBaseCappingPolicy::NoBaseCapping
902 Если (UseSettings.BaseCapping == EMeshApproximationBaseCappingType::ConvexPolygon)
904   Записывает в Options.BaseCappingPolicy значение IGeometryProcessing_ApproximateActors::EBaseCappingPolicy::ConvexPolygon
906 Иначе
906   Если (UseSettings.BaseCapping == EMeshApproximationBaseCappingType::ConvexSolid)
908     Записывает в Options.BaseCappingPolicy значение IGeometryProcessing_ApproximateActors::EBaseCappingPolicy::ConvexSolid
911 Записывает в Options.ClampVoxelDimension значение UseSettings.ClampVoxelDimension
912 Записывает в Options.WindingThreshold значение UseSettings.WindingThreshold
913 Записывает в Options.bApplyMorphology значение UseSettings.bFillGaps
914 Записывает в Options.MorphologyDistanceMeters значение UseSettings.GapDistance
916 Если (UseSettings.GroundClipping == EMeshApproximationGroundPlaneClippingPolicy::NoGroundClipping)
918   Записывает в Options.GroundPlanePolicy значение EGroundPlanePolicy::NoGroundPlane
919   Записывает в Options.GroundPlaneClippingPolicy значение IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::NoClipping
921 Иначе
921   Если (UseSettings.GroundClipping == EMeshApproximationGroundPlaneClippingPolicy::DiscardWithZPlane)
923     Записывает в Options.GroundPlanePolicy значение EGroundPlanePolicy::FixedZHeightGroundPlane
924     Записывает в Options.GroundPlaneZHeight значение UseSettings.GroundClippingZHeight
925     Записывает в Options.GroundPlaneClippingPolicy значение IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::DiscardFullyHiddenFaces
927   Иначе
927     Если (UseSettings.GroundClipping == EMeshApproximationGroundPlaneClippingPolicy::CutWithZPlane)
929       Записывает в Options.GroundPlanePolicy значение EGroundPlanePolicy::FixedZHeightGroundPlane
930       Записывает в Options.GroundPlaneZHeight значение UseSettings.GroundClippingZHeight
931       Записывает в Options.GroundPlaneClippingPolicy значение IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::CutFaces
933     Иначе
933       Если (UseSettings.GroundClipping == EMeshApproximationGroundPlaneClippingPolicy::CutAndFillWithZPlane)
935         Записывает в Options.GroundPlanePolicy значение EGroundPlanePolicy::FixedZHeightGroundPlane
936         Записывает в Options.GroundPlaneZHeight значение UseSettings.GroundClippingZHeight
937         Записывает в Options.GroundPlaneClippingPolicy значение IGeometryProcessing_ApproximateActors::EGroundPlaneClippingPolicy::CutFacesAndFill
942 Записывает в Options.OcclusionPolicy значение (UseSettings.OcclusionMethod == EOccludedGeometryFilteringPolicy::VisibilityBasedFiltering) ? IGeometryProcessing_ApproximateActors::EOcclusionPolicy::VisibilityBased : IGeometryProcessing_ApproximateActors::EOcclusionPolicy::None
944 Записывает в Options.bAddDownwardFacesOccluder значение UseSettings.bOccludeFromBottom
946 Записывает в Options.FixedTriangleCount значение UseSettings.TargetTriCount
947 Если (UseSettings.SimplifyMethod == EMeshApproximationSimplificationPolicy::TrianglesPerArea)
949   Записывает в Options.MeshSimplificationPolicy значение IGeometryProcessing_ApproximateActors::ESimplificationPolicy::TrianglesPerUnitSqMeter
950   Записывает в Options.SimplificationTargetMetric значение UseSettings.TrianglesPerM
952 Иначе
952   Если (UseSettings.SimplifyMethod == EMeshApproximationSimplificationPolicy::GeometricTolerance)
954     Записывает в Options.MeshSimplificationPolicy значение IGeometryProcessing_ApproximateActors::ESimplificationPolicy::GeometricTolerance
955     Записывает в Options.SimplificationTargetMetric значение UseSettings.GeometricDeviation
957   Иначе
959     Записывает в Options.MeshSimplificationPolicy значение IGeometryProcessing_ApproximateActors::ESimplificationPolicy::FixedTriangleCount
961 Записывает в Options.bEnableFastSimplifyPrePass значение UseSettings.bEnableSimplifyPrePass
963 Записывает в Options.UVPolicy значение IGeometryProcessing_ApproximateActors::EUVGenerationPolicy::PreferXAtlas
964 Если (UseSettings.UVGenerationMethod == EMeshApproximationUVGenerationPolicy::PreferUVAtlas)
966   Записывает в Options.UVPolicy значение IGeometryProcessing_ApproximateActors::EUVGenerationPolicy::PreferUVAtlas
968 Иначе
968   Если (UseSettings.UVGenerationMethod == EMeshApproximationUVGenerationPolicy::PreferPatchBuilder)
970     Записывает в Options.UVPolicy значение IGeometryProcessing_ApproximateActors::EUVGenerationPolicy::PreferPatchBuilder
972 Записывает в Options.PatchBuilderInitialPatchCount значение FMath::Clamp(UseSettings.InitialPatchCount, 1, 99999)
973 Записывает в Options.PatchBuilderCurvatureAlignment значение FMath::Clamp(UseSettings.CurvatureAlignment, 0.001, 1000.0)
974 Записывает в Options.PatchBuilderMergingThreshold значение FMath::Clamp(UseSettings.MergingThreshold, 1.0, 9999.0)
975 Записывает в Options.PatchBuilderMaxNormalDeviationDeg значение FMath::Clamp(UseSettings.MaxAngleDeviation, 0.0, 180)
977 Записывает в Options.bCalculateHardNormals значение UseSettings.bEstimateHardNormals
978 Записывает в Options.HardNormalsAngleDeg значение FMath::Clamp(UseSettings.HardNormalAngle, 0.001f, 89.99f)
980 Записывает в Options.TextureImageSize значение UseSettings.MaterialSettings.TextureSize.X
982 Если (UseSettings.MaterialSettings.TextureSizingType == TextureSizingType_UseSingleTextureSize)
984   Записывает в Options.TextureSizePolicy значение ETextureSizePolicy::TextureSize
986 Иначе
986   Если (UseSettings.MaterialSettings.TextureSizingType == TextureSizingType_UseAutomaticBiasedSizes)
988     Записывает в Options.TextureSizePolicy значение ETextureSizePolicy::CustomTextureSize
990     Объявляет — int32 NormalSize = Options.TextureImageSize;
991     Объявляет — int32 BaseColorSize = FMath::Max(Options.TextureImageSize >> 1, 32);
992     Объявляет — int32 PropertiesSize = FMath::Max(Options.TextureImageSize >> 2, 16);
994     Записывает в Options.CustomTextureSizeBaseColor значение BaseColorSize
995     Записывает в Options.CustomTextureSizeRoughness значение PropertiesSize
996     Записывает в Options.CustomTextureSizeMetallic значение PropertiesSize
997     Записывает в Options.CustomTextureSizeSpecular значение PropertiesSize
998     Записывает в Options.CustomTextureSizeEmissive значение PropertiesSize
999     Записывает в Options.CustomTextureSizeNormalMap значение NormalSize
1001   Иначе
1001     Если (UseSettings.MaterialSettings.TextureSizingType == TextureSizingType_UseManualOverrideTextureSize)
1003       Записывает в Options.TextureSizePolicy значение ETextureSizePolicy::CustomTextureSize
1005       Записывает в Options.CustomTextureSizeBaseColor значение UseSettings.MaterialSettings.DiffuseTextureSize.X
1006       Записывает в Options.CustomTextureSizeRoughness значение UseSettings.MaterialSettings.RoughnessTextureSize.X
1007       Записывает в Options.CustomTextureSizeMetallic значение UseSettings.MaterialSettings.MetallicTextureSize.X
1008       Записывает в Options.CustomTextureSizeSpecular значение UseSettings.MaterialSettings.SpecularTextureSize.X
1009       Записывает в Options.CustomTextureSizeEmissive значение UseSettings.MaterialSettings.EmissiveTextureSize.X
1010       Записывает в Options.CustomTextureSizeNormalMap значение UseSettings.MaterialSettings.NormalTextureSize.X
1013 Записывает в Options.AntiAliasMultiSampling значение FMath::Max(1, UseSettings.MultiSamplingAA)
1015 Записывает в Options.RenderCaptureImageSize значение (UseSettings.RenderCaptureResolution == 0) ? Options.TextureImageSize : UseSettings.RenderCaptureResolution
1017 Записывает в Options.FieldOfViewDegrees значение UseSettings.CaptureFieldOfView
1018 Записывает в Options.NearPlaneDist значение UseSettings.NearPlaneDist
1020 Записывает в Options.bMaximizeBakeParallelism значение UseSettings.bEnableParallelBaking
1022 Записывает в Options.bVerbose значение UseSettings.bPrintDebugMessages
1023 Записывает в Options.bWriteDebugMesh значение UseSettings.bEmitFullDebugMesh
1026 Записывает в Options.bGenerateNaniteEnabledMesh значение UseSettings.bGenerateNaniteEnabledMesh
1027 Записывает в Options.NaniteFallbackTarget значение UseSettings.NaniteFallbackTarget == ::ENaniteFallbackTarget::Auto ? IGeometryProcessing_ApproximateActors::ENaniteFallbackTarget::Auto : (UseSettings.NaniteFallbackTarget == ::ENaniteFallbackTarget::PercentTriangles ? IGeometryProcessing_ApproximateActors::ENaniteFallbackTarget::PercentTriangles : IGeometryProcessing_ApproximateActors::ENaniteFallbackTarget::RelativeError)
1029 Записывает в Options.NaniteFallbackPercentTriangles значение UseSettings.NaniteFallbackPercentTriangles
1030 Записывает в Options.NaniteFallbackRelativeError значение UseSettings.NaniteFallbackRelativeError
1033 Записывает в Options.bAllowDistanceField значение UseSettings.bAllowDistanceField
1036 Записывает в Options.bSupportRayTracing значение UseSettings.bSupportRayTracing
1039 Записывает в Options.bBakeBaseColor значение true
1040 Записывает в Options.bBakeRoughness значение UseSettings.MaterialSettings.bRoughnessMap
1041 Записывает в Options.bBakeMetallic значение UseSettings.MaterialSettings.bMetallicMap
1042 Записывает в Options.bBakeSpecular значение UseSettings.MaterialSettings.bSpecularMap
1043 Записывает в Options.bBakeEmissive значение UseSettings.MaterialSettings.bEmissiveMap
1044 Записывает в Options.bBakeNormalMap значение UseSettings.MaterialSettings.bNormalMap
1046 Возвращает Options
```

<a id="sym-257769"></a>

## FApproximateActorsImpl::ApproximateActors

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 1050 · function

```
void FApproximateActorsImpl::ApproximateActors(const FInput & Input,const FOptions & Options,FResults & ResultsOut)
```

AST · строки 1050–1057

```
1052 Объявляет — int32 ActorClusters = 1;
1053 Объявляет — FScopedSlowTask Progress(1.f, LOCTEXT("ApproximatingActors", "Generating Actor Approximation..."));
1054 Вызывает Progress.MakeDialog(true)
1055 Вызывает Progress.EnterProgressFrame(1.f)
1056 Вызывает GenerateApproximationForActorSet(Input, Options, ResultsOut)
```

<a id="sym-257770"></a>

## FApproximateActorsImpl::GenerateApproximationForActorSet

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 1062 · function

```
void FApproximateActorsImpl::GenerateApproximationForActorSet(const FInput & Input,const FOptions & Options,FResults & ResultsOut)
```

AST · строки 1062–1396

```
1064 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate)
1066 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(CVarApproximateActorsRDOCCapture.GetValueOnAnyThread() == 1, TEXT("ApproximateActors"));
1068 Если (Options.BasePolicy == IGeometryProcessing_ApproximateActors::EApproximationPolicy::MeshAndGeneratedMaterial)
1072   Если (!AllowDebugViewmodes())
1074     Вызывает UE_LOGF(LogApproximateActors, Error, "Debug view modes not are available - unable to generate material")
1075     Записывает в ResultsOut.ResultCode значение EResultCode::MaterialGenerationFailed
1076     Завершает вызов без значения
1086 Объявляет — FScopedSlowTask Progress(11.f, LOCTEXT("ApproximatingActors", "Generating Actor Approximation..."));
1087 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("BuildingScene", "Building Scene..."))
1089 Объявляет — float ApproxAccuracy = Options.WorldSpaceApproximationAccuracyMeters * 100.0;
1091 Объявляет — TUniquePtr<FMeshSceneAdapter> Scene = MakeUnique<FMeshSceneAdapter>();
1092 Объявляет — FMeshSceneAdapterBuildOptions SceneBuildOptions;
1093 Записывает в SceneBuildOptions.bIgnoreStaticMeshSourceData значение (Options.MeshDataLODPolicy == EMeshDataSourceLODPolicy::LOD0RenderMeshes)
1094 Записывает в SceneBuildOptions.bThickenThinMeshes значение Options.bAutoThickenThinParts
1095 Записывает в SceneBuildOptions.DesiredMinThickness значение Options.AutoThickenThicknessMeters * 100.0
1097 Записывает в SceneBuildOptions.bFilterTinyObjects значение Options.bIgnoreTinyParts
1098 Записывает в SceneBuildOptions.TinyObjectBoxMaxDimension значение Options.TinyPartMaxDimensionMeters
1099 Записывает в SceneBuildOptions.bOnlySurfaceMaterials значение true
1100 Записывает в SceneBuildOptions.bEnableUVQueries значение SceneBuildOptions.bEnableNormalsQueries = false
1101 Записывает в SceneBuildOptions.bPrintDebugMessages значение Options.bVerbose
1104 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_BuildScene)
1105 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Adding Actors"))
1106 Вызывает Scene->AddActors(Input.Actors)
1107 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Adding Components"))
1108 Вызывает Scene->AddComponents(Input.Components)
1111 Если (!Scene->IsValid())
1113   Вызывает UE_LOGF(LogApproximateActors, Warning, "No valid input actors/components - unable to generate mesh")
1114   Записывает в ResultsOut.ResultCode значение EResultCode::MeshGenerationFailed
1115   Завершает вызов без значения
1119 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Building Scene"))
1120 Вызывает Scene->Build(SceneBuildOptions)
1123 Если (Options.bVerbose)
1125   Объявляет — FMeshSceneAdapter::FStatistics Stats;
1126   Вызывает Scene->GetGeometryStatistics(Stats)
1127   Вызывает UE_LOGF(LogApproximateActors, Log, "%lld triangles in %lld unique meshes, total %lld triangles in %lld instances", Stats.UniqueMeshTriangleCount, Stats.UniqueMeshCount, Stats.InstanceMeshTriangleCount, Stats.InstanceMeshCount)
1132 Если (Options.BaseCappingPolicy != EBaseCappingPolicy::NoBaseCapping)
1134   Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Capping"))
1136   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_Capping)
1138   Объявляет — double UseThickness = 0.0;
1139   Если (Options.BaseCappingPolicy == EBaseCappingPolicy::ConvexSolid)
1141     Записывает в UseThickness значение (Options.BaseThicknessOverrideMeters != 0) ? (Options.BaseThicknessOverrideMeters * 100.0) : (Options.bAutoThickenThinParts ? SceneBuildOptions.DesiredMinThickness : 1.25 * ApproxAccuracy)
1145   Объявляет — double UseHeight = (Options.BaseHeightOverrideMeters != 0) ? (Options.BaseHeightOverrideMeters * 100.0) : (2.0 * ApproxAccuracy);
1146   Вызывает Scene->GenerateBaseClosingMesh(UseHeight, UseThickness)
1149 Объявляет — FDynamicMesh3 DebugMesh;
1150 Объявляет — FDynamicMesh3* WriteDebugMesh = nullptr;
1151 Если (Options.bWriteDebugMesh)
1153   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApproximateActorsImpl_Generate_DebugMesh)
1154   Вызывает DebugMesh.EnableAttributes()
1155   Вызывает Scene->GetAccumulatedMesh(DebugMesh)
1156   Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&DebugMesh)
1157   Записывает в WriteDebugMesh значение &DebugMesh
1161 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Building Cache"))
1162 Вызывает Scene->BuildSpatialEvaluationCache()
1167 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Building Approx Mesh"))
1171 Объявляет — TFuture<TSharedPtr<FApproximationMeshData>> GenerateMeshFuture = Async(EAsyncExecution::ThreadPool, [&Scene, Options, ApproxAccuracy]() { return GenerateApproximationMesh( MoveTemp(Scene), Options, ApproxAccuracy); });
1176 Объявляет — FDynamicMesh3 FinalMesh;
1177 Объявляет — FMeshTangentsd FinalMeshTangents;
1178 Объявляет — auto WaitForMeshAvailable = [&]() { TSharedPtr<FApproximationMeshData> ApproximationMeshData = GenerateMeshFuture.Get(); ResultsOut.ResultCode = ApproximationMeshData->ResultCode; FinalMesh = MoveTemp(ApproximationMeshData->Mesh); FinalMeshTangents = MoveTemp(ApproximationMeshData->Tangents); };
1187 Если (Options.BasePolicy == IGeometryProcessing_ApproximateActors::EApproximationPolicy::CollisionMesh)
1189   Вызывает WaitForMeshAvailable()
1190   Если (ResultsOut.ResultCode == EResultCode::Success)
1192     Вызывает EmitGeneratedMeshAsset(Options, ResultsOut, &FinalMesh, nullptr, WriteDebugMesh)
1194   Завершает вызов без значения
1198 Если (Options.bMaximizeBakeParallelism == false)
1200   Вызывает WaitForMeshAvailable()
1201   Если (ResultsOut.ResultCode != EResultCode::Success)
1203     Завершает вызов без значения
1210 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("CapturingScene", "Capturing Scene..."))
1211 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Capture Photos"))
1213 Объявляет — TUniquePtr<FSceneCapturePhotoSet> SceneCapture = CapturePhotoSet(Input, Options);
1216 Если (Options.bMaximizeBakeParallelism == true)
1218   Вызывает WaitForMeshAvailable()
1219   Если (ResultsOut.ResultCode != EResultCode::Success)
1221     Завершает вызов без значения
1229 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("BakingTextures", "Baking Textures..."))
1230 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Bake Textures"))
1232 Объявляет — FOptions OverridenOptions = Options;
1235 Если (OverridenOptions.TextureSizePolicy == ETextureSizePolicy::TexelDensity)
1237   Записывает в OverridenOptions.TextureSizePolicy значение ETextureSizePolicy::TextureSize
1238   Записывает в OverridenOptions.TextureImageSize значение FMaterialUtilities::GetTextureSizeFromTargetTexelDensity(FinalMesh, OverridenOptions.MeshTexelDensity)
1241 Если (OverridenOptions.TextureSizePolicy == ETextureSizePolicy::TextureSize)
1244   Записывает в OverridenOptions.TextureImageSize значение FMath::RoundUpToPowerOfTwo(OverridenOptions.TextureImageSize)
1245   Записывает в OverridenOptions.CustomTextureSizeBaseColor значение OverridenOptions.TextureImageSize
1246   Записывает в OverridenOptions.CustomTextureSizeRoughness значение OverridenOptions.TextureImageSize
1247   Записывает в OverridenOptions.CustomTextureSizeMetallic значение OverridenOptions.TextureImageSize
1248   Записывает в OverridenOptions.CustomTextureSizeSpecular значение OverridenOptions.TextureImageSize
1249   Записывает в OverridenOptions.CustomTextureSizeEmissive значение OverridenOptions.TextureImageSize
1250   Записывает в OverridenOptions.CustomTextureSizeNormalMap значение OverridenOptions.TextureImageSize
1252 Иначе
1254   Записывает в OverridenOptions.CustomTextureSizeBaseColor значение FMath::RoundUpToPowerOfTwo(OverridenOptions.CustomTextureSizeBaseColor)
1255   Записывает в OverridenOptions.CustomTextureSizeRoughness значение FMath::RoundUpToPowerOfTwo(OverridenOptions.CustomTextureSizeRoughness)
1256   Записывает в OverridenOptions.CustomTextureSizeMetallic значение FMath::RoundUpToPowerOfTwo(OverridenOptions.CustomTextureSizeMetallic)
1257   Записывает в OverridenOptions.CustomTextureSizeSpecular значение FMath::RoundUpToPowerOfTwo(OverridenOptions.CustomTextureSizeSpecular)
1258   Записывает в OverridenOptions.CustomTextureSizeEmissive значение FMath::RoundUpToPowerOfTwo(OverridenOptions.CustomTextureSizeEmissive)
1259   Записывает в OverridenOptions.CustomTextureSizeNormalMap значение FMath::RoundUpToPowerOfTwo(OverridenOptions.CustomTextureSizeNormalMap)
1263   Записывает в OverridenOptions.TextureImageSize значение OverridenOptions.CustomTextureSizeBaseColor
1264   Записывает в OverridenOptions.TextureImageSize значение FMath::Max(OverridenOptions.TextureImageSize, OverridenOptions.CustomTextureSizeRoughness)
1265   Записывает в OverridenOptions.TextureImageSize значение FMath::Max(OverridenOptions.TextureImageSize, OverridenOptions.CustomTextureSizeMetallic)
1266   Записывает в OverridenOptions.TextureImageSize значение FMath::Max(OverridenOptions.TextureImageSize, OverridenOptions.CustomTextureSizeSpecular)
1267   Записывает в OverridenOptions.TextureImageSize значение FMath::Max(OverridenOptions.TextureImageSize, OverridenOptions.CustomTextureSizeEmissive)
1268   Записывает в OverridenOptions.TextureImageSize значение FMath::Max(OverridenOptions.TextureImageSize, OverridenOptions.CustomTextureSizeNormalMap)
1272 Объявляет — FGeneratedResultTextures GeneratedTextures;
1273 Вызывает BakeTexturesFromPhotoCapture(SceneCapture, OverridenOptions, GeneratedTextures, &FinalMesh, &FinalMeshTangents)
1277 Вызывает Progress.EnterProgressFrame(1.f, LOCTEXT("Writing Assets", "Writing Assets..."))
1278 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Create Material"))
1281 Объявляет — UMaterialInterface* UseBaseMaterial = (Options.BakeMaterial != nullptr) ? Options.BakeMaterial : Options.bUsePackedMRS ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/FullMaterialBakeOutputMaterial_PackedMRS")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/FullMaterialBakeOutputMaterial"));
1286 Объявляет — FMaterialAssetOptions MatOptions;
1287 Записывает в MatOptions.NewAssetPath значение Options.BasePackagePath + TEXT("_Material")
1288 Объявляет — FMaterialAssetResults MatResults;
1289 Объявляет — ECreateMaterialResult MatResult = UE::AssetUtils::CreateDerivedMaterialInstance(UseBaseMaterial, MatOptions, MatResults);
1290 Объявляет — UMaterialInstanceConstant* NewMaterial = nullptr;
1291 Если (ensure(MatResult == ECreateMaterialResult::Ok))
1293   Записывает в NewMaterial значение MatResults.NewMaterialInstance
1294   Вызывает ResultsOut.NewMaterials.Add(NewMaterial)
1298 Объявляет — FString BaseTexturePath = MatOptions.NewAssetPath;
1299 Объявляет — auto WriteTextureLambda = [BaseTexturePath, NewMaterial, &ResultsOut]( UTexture2D* Texture, FTexture2DBuilder::ETextureType Type, FName MaterialParamName, FName SwitchName) { if (Texture) { FTexture2DBuilder::CopyPlatformDataToSourceData(Texture, Type); if (Type == FTexture2DBuilder::ETextureType::Roughness || Type == FTexture2DBuilder::ETextureType::Metallic || Type == FTexture2DBuilder::ETextureType::Specular) { UE::AssetUtils::ConvertToSingleChannel(Texture); } // Make sure the texture is a VT if required by the material sampler if (NewMaterial != nullptr) { UTexture* DefaultTexture = nullptr; NewMaterial->GetTextureParameterValue(MaterialParamName, DefaultTexture); if (ensure(DefaultTexture)) { Texture->VirtualTextureStreaming = DefaultTexture->VirtualTextureStreaming; } } FTexture2DAssetOptions TexOptions; TexOptions.NewAssetPath = BaseTexturePath + TEXT("_") + MaterialParamName.ToString(); FTexture2DAssetResults Results; ECreateTexture2DResult TexResult = UE::AssetUtils::SaveGeneratedTexture2DAsset(Texture, TexOptions, Results); if (ensure(TexResult == ECreateTexture2DResult::Ok)) { ResultsOut.NewTextures.Add(Texture); if (NewMaterial != nullptr) { NewMaterial->SetTextureParameterValueEditorOnly(MaterialParamName, Texture); } } } if (NewMaterial && SwitchName != NAME_None) { FGuid SwitchGuid; bool bUnusedValue = false; if (NewMaterial->GetStaticSwitchParameterValue(SwitchName, bUnusedValue, SwitchGuid)) { const bool bUseSwitchValue = true; NewMaterial->SetStaticSwitchParameterValueEditorOnly(SwitchName, bUseSwitchValue); } } };
1353 Вызывает TRACE_BOOKMARK(TEXT("ApproximateActors-Write Textures"))
1356 Если (Options.bBakeBaseColor)
1358   Вызывает WriteTextureLambda(GeneratedTextures.BaseColorMap, FTexture2DBuilder::ETextureType::Color, Options.BaseColorTexParamName, Options.BaseColorSwitchName)
1360 Если (Options.bBakeEmissive)
1362   Вызывает WriteTextureLambda(GeneratedTextures.EmissiveMap, FTexture2DBuilder::ETextureType::EmissiveHDR, Options.EmissiveTexParamName, Options.EmissiveSwitchName)
1364 Если (Options.bBakeNormalMap)
1366   Вызывает WriteTextureLambda(GeneratedTextures.NormalMap, FTexture2DBuilder::ETextureType::NormalMap, Options.NormalTexParamName, Options.NormalSwitchName)
1369 Если ((Options.bBakeRoughness || Options.bBakeMetallic || Options.bBakeSpecular) && Options.bUsePackedMRS)
1371   Вызывает WriteTextureLambda(GeneratedTextures.PackedMRSMap, FTexture2DBuilder::ETextureType::ColorLinear, Options.PackedMRSTexParamName, Options.PackedMRSSwitchName)
1373 Если (Options.bBakeRoughness)
1375   Вызывает WriteTextureLambda(GeneratedTextures.RoughnessMap, FTexture2DBuilder::ETextureType::Roughness, Options.RoughnessTexParamName, Options.RoughnessSwitchName)
1377 Если (Options.bBakeMetallic)
1379   Вызывает WriteTextureLambda(GeneratedTextures.MetallicMap, FTexture2DBuilder::ETextureType::Metallic, Options.MetallicTexParamName, Options.MetallicSwitchName)
1381 Если (Options.bBakeSpecular)
1383   Вызывает WriteTextureLambda(GeneratedTextures.SpecularMap, FTexture2DBuilder::ETextureType::Specular, Options.SpecularTexParamName, Options.SpecularSwitchName)
1389 Если (NewMaterial != nullptr)
1391   Вызывает NewMaterial->PostEditChange()
1394 Вызывает EmitGeneratedMeshAsset(Options, ResultsOut, &FinalMesh, NewMaterial, WriteDebugMesh)
1395 Записывает в ResultsOut.ResultCode значение EResultCode::Success
```

<a id="sym-257771"></a>

## FApproximateActorsImpl::GenerateApproximationForActorSet::__anon99dde9040f02

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 1172 · function

```
FApproximateActorsImpl::GenerateApproximationForActorSet::__anon99dde9040f02()
```

Лямбда AST · строки 1172–1174

```
1171 Захват лямбды — [&Scene, Options, ApproxAccuracy]
1173 Возвращает GenerateApproximationMesh( MoveTemp(Scene), Options, ApproxAccuracy)
```

<a id="sym-257772"></a>

## FApproximateActorsImpl::GenerateApproximationForActorSet::__anon99dde9041002

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 1179 · function

```
FApproximateActorsImpl::GenerateApproximationForActorSet::__anon99dde9041002()
```

Лямбда AST · строки 1179–1184

```
1178 Захват лямбды — [&]
1180 Объявляет — TSharedPtr<FApproximationMeshData> ApproximationMeshData = GenerateMeshFuture.Get();
1181 Записывает в ResultsOut.ResultCode значение ApproximationMeshData->ResultCode
1182 Записывает в FinalMesh значение MoveTemp(ApproximationMeshData->Mesh)
1183 Записывает в FinalMeshTangents значение MoveTemp(ApproximationMeshData->Tangents)
```

<a id="sym-257773"></a>

## FApproximateActorsImpl::GenerateApproximationForActorSet::__anon99dde9041102

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 1304 · function

```
FApproximateActorsImpl::GenerateApproximationForActorSet::__anon99dde9041102( UTexture2D* Texture, FTexture2DBuilder::ETextureType Type, FName MaterialParamName, FName SwitchName)
```

Лямбда AST · строки 1304–1351

```
1299 Захват лямбды — [BaseTexturePath, NewMaterial, &ResultsOut]
1305 Если (Texture)
1307   Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(Texture, Type)
1309   Если (Type == FTexture2DBuilder::ETextureType::Roughness || Type == FTexture2DBuilder::ETextureType::Metallic || Type == FTexture2DBuilder::ETextureType::Specular)
1313     Вызывает UE::AssetUtils::ConvertToSingleChannel(Texture)
1317   Если (NewMaterial != nullptr)
1319     Объявляет — UTexture* DefaultTexture = nullptr;
1320     Вызывает NewMaterial->GetTextureParameterValue(MaterialParamName, DefaultTexture)
1321     Если (ensure(DefaultTexture))
1323       Записывает в Texture->VirtualTextureStreaming значение DefaultTexture->VirtualTextureStreaming
1327   Объявляет — FTexture2DAssetOptions TexOptions;
1328   Записывает в TexOptions.NewAssetPath значение BaseTexturePath + TEXT("_") + MaterialParamName.ToString()
1329   Объявляет — FTexture2DAssetResults Results;
1330   Объявляет — ECreateTexture2DResult TexResult = UE::AssetUtils::SaveGeneratedTexture2DAsset(Texture, TexOptions, Results);
1331   Если (ensure(TexResult == ECreateTexture2DResult::Ok))
1333     Вызывает ResultsOut.NewTextures.Add(Texture)
1334     Если (NewMaterial != nullptr)
1336       Вызывает NewMaterial->SetTextureParameterValueEditorOnly(MaterialParamName, Texture)
1341 Если (NewMaterial && SwitchName != NAME_None)
1343   Объявляет — FGuid SwitchGuid;
1344   Объявляет — bool bUnusedValue = false;
1345   Если (NewMaterial->GetStaticSwitchParameterValue(SwitchName, bUnusedValue, SwitchGuid))
1347     Объявляет — const bool bUseSwitchValue = true;
1348     Вызывает NewMaterial->SetStaticSwitchParameterValueEditorOnly(SwitchName, bUseSwitchValue)
```

<a id="sym-257774"></a>

## FApproximateActorsImpl::EmitGeneratedMeshAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/ApproximateActorsImpl.cpp, строка 1399 · function

```
UStaticMesh * FApproximateActorsImpl::EmitGeneratedMeshAsset(const FOptions & Options,FResults & ResultsOut,FDynamicMesh3 * FinalMesh,UMaterialInterface * Material,FDynamicMesh3 * DebugMesh)
```

AST · строки 1399–1465

```
1406 Объявляет — FStaticMeshAssetOptions MeshAssetOptions;
1408 Записывает в MeshAssetOptions.CollisionType значение ECollisionTraceFlag::CTF_UseSimpleAsComplex
1409 Записывает в MeshAssetOptions.bEnableRecomputeTangents значение false
1411 Записывает в MeshAssetOptions.NewAssetPath значение Options.BasePackagePath
1412 Вызывает MeshAssetOptions.SourceMeshes.DynamicMeshes.Add(FinalMesh)
1414 Записывает в MeshAssetOptions.bGenerateNaniteEnabledMesh значение Options.bGenerateNaniteEnabledMesh
1415 Записывает в MeshAssetOptions.NaniteSettings.bEnabled значение Options.bGenerateNaniteEnabledMesh
1416 Записывает в MeshAssetOptions.NaniteSettings.FallbackTarget значение Options.NaniteFallbackTarget == IGeometryProcessing_ApproximateActors::ENaniteFallbackTarget::Auto ? ::ENaniteFallbackTarget::Auto : (Options.NaniteFallbackTarget == IGeometryProcessing_ApproximateActors::ENaniteFallbackTarget::PercentTriangles ? ::ENaniteFallbackTarget::PercentTriangles : ::ENaniteFallbackTarget::RelativeError)
1418 Записывает в MeshAssetOptions.NaniteSettings.FallbackPercentTriangles значение Options.NaniteFallbackPercentTriangles
1419 Записывает в MeshAssetOptions.NaniteSettings.FallbackRelativeError значение Options.NaniteFallbackRelativeError
1421 Записывает в MeshAssetOptions.bSupportRayTracing значение Options.bSupportRayTracing
1422 Записывает в MeshAssetOptions.bAllowDistanceField значение Options.bAllowDistanceField
1423 Записывает в MeshAssetOptions.bGenerateLightmapUVs значение Options.bGenerateLightmapUVs
1424 Записывает в MeshAssetOptions.bCreatePhysicsBody значение Options.bCreatePhysicsBody
1426 Записывает в MeshAssetOptions.bBuildReversedIndexBuffer значение Options.bBuildReversedIndexBuffer
1428 Если (Material)
1430   Вызывает MeshAssetOptions.AssetMaterials.Add(Material)
1432 Иначе
1434   Вызывает MeshAssetOptions.AssetMaterials.Add(UMaterial::GetDefaultMaterial(MD_Surface))
1437 Записывает в MeshAssetOptions.bDeferPostEditChange значение true
1439 Объявляет — FStaticMeshResults MeshAssetOutputs;
1440 Объявляет — ECreateStaticMeshResult ResultCode = UE::AssetUtils::CreateStaticMeshAsset(MeshAssetOptions, MeshAssetOutputs);
1441 Вызывает ensure(ResultCode == ECreateStaticMeshResult::Ok)
1444 Объявляет — UStaticMesh::FBuildParameters BuildParameters;
1445 Записывает в BuildParameters.bInSilent значение true
1446 Записывает в BuildParameters.bInRebuildUVChannelData значение true
1447 Записывает в BuildParameters.bInEnforceLightmapRestrictions значение true
1449 Вызывает MeshAssetOutputs.StaticMesh->Build(BuildParameters)
1451 Вызывает ResultsOut.NewMeshAssets.Add(MeshAssetOutputs.StaticMesh)
1453 Если (DebugMesh != nullptr)
1455   Объявляет — FStaticMeshAssetOptions DebugMeshAssetOptions = MeshAssetOptions;
1456   Записывает в DebugMeshAssetOptions.NewAssetPath значение Options.BasePackagePath + TEXT("_DEBUG")
1457   Вызывает DebugMeshAssetOptions.SourceMeshes.DynamicMeshes.Reset(1)
1458   Вызывает DebugMeshAssetOptions.SourceMeshes.DynamicMeshes.Add(DebugMesh)
1460   Объявляет — FStaticMeshResults DebugMeshAssetOutputs;
1461   Вызывает UE::AssetUtils::CreateStaticMeshAsset(DebugMeshAssetOptions, DebugMeshAssetOutputs)
1464 Возвращает MeshAssetOutputs.StaticMesh
```

<a id="sym-257775"></a>

## FGeometryProcessingAdaptersModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/GeometryProcessingAdaptersModule.cpp, строка 13 · function

```
void FGeometryProcessingAdaptersModule::StartupModule()
```

AST · строки 13–28

```
17 Записывает в ApproximateActors значение MakeShared<FApproximateActorsImpl>()
18 Если (ApproximateActors.IsValid())
20   Вызывает IModularFeatures::Get().RegisterModularFeature(IGeometryProcessing_ApproximateActors::GetModularFeatureName(), ApproximateActors.Get())
23 Записывает в MeshAutoUV значение MakeShared<FMeshAutoUVImpl>()
24 Если (MeshAutoUV.IsValid())
26   Вызывает IModularFeatures::Get().RegisterModularFeature(IGeometryProcessing_MeshAutoUV::GetModularFeatureName(), MeshAutoUV.Get())
```

<a id="sym-257776"></a>

## FGeometryProcessingAdaptersModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/GeometryProcessingAdaptersModule.cpp, строка 30 · function

```
void FGeometryProcessingAdaptersModule::ShutdownModule()
```

AST · строки 30–46

```
35 Если ( ApproximateActors.IsValid() )
37   Вызывает IModularFeatures::Get().UnregisterModularFeature(IGeometryProcessing_ApproximateActors::GetModularFeatureName(), ApproximateActors.Get())
38   Записывает в ApproximateActors значение nullptr
41 Если (MeshAutoUV.IsValid())
43   Вызывает IModularFeatures::Get().UnregisterModularFeature(IGeometryProcessing_MeshAutoUV::GetModularFeatureName(), MeshAutoUV.Get())
44   Записывает в MeshAutoUV значение nullptr
```

<a id="sym-257777"></a>

## FMeshAutoUVImpl::ConstructDefaultOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/MeshAutoUVImpl.cpp, строка 14 · function

```
IGeometryProcessing_MeshAutoUV::FOptions FMeshAutoUVImpl::ConstructDefaultOptions()
```

Возвращает результат IGeometryProcessing_MeshAutoUV::FOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает IGeometryProcessing_MeshAutoUV::FOptions()
```

<a id="sym-257778"></a>

## FMeshAutoUVImpl::GenerateUVs

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Private/MeshAutoUVImpl.cpp, строка 19 · function

```
void FMeshAutoUVImpl::GenerateUVs(FMeshDescription & InOutMesh,const IGeometryProcessing_MeshAutoUV::FOptions & Options,IGeometryProcessing_MeshAutoUV::FResults & ResultsOut)
```

AST · строки 19–94

```
21 Объявляет — TSharedPtr<UE::Geometry::FDynamicMesh3, ESPMode::ThreadSafe> DynamicMesh = MakeShared<UE::Geometry::FDynamicMesh3, ESPMode::ThreadSafe>();
22 Объявляет — FMeshDescriptionToDynamicMesh MeshDescriptionToDynamicMesh;
23 Вызывает MeshDescriptionToDynamicMesh.Convert(&InOutMesh, *DynamicMesh)
25 Объявляет — UE::Geometry::FParameterizeMeshOp ParameterizeMeshOp;
26 Записывает в ParameterizeMeshOp.InputMesh значение DynamicMesh
27 Записывает в ParameterizeMeshOp.Stretch значение Options.UVAtlasStretch
28 Записывает в ParameterizeMeshOp.NumCharts значение Options.UVAtlasNumCharts
29 Записывает в ParameterizeMeshOp.XAtlasMaxIterations значение Options.XAtlasMaxIterations
31 Записывает в ParameterizeMeshOp.InitialPatchCount значение Options.NumInitialPatches
32 Записывает в ParameterizeMeshOp.PatchCurvatureAlignmentWeight значение Options.CurvatureAlignment
33 Записывает в ParameterizeMeshOp.PatchMergingMetricThresh значение Options.MergingThreshold
34 Записывает в ParameterizeMeshOp.PatchMergingAngleThresh значение Options.MaxAngleDeviationDeg
35 Записывает в ParameterizeMeshOp.ExpMapNormalSmoothingSteps значение Options.SmoothingSteps
36 Записывает в ParameterizeMeshOp.ExpMapNormalSmoothingAlpha значение Options.SmoothingAlpha
38 Записывает в ParameterizeMeshOp.bEnablePacking значение Options.bAutoPack
39 Записывает в ParameterizeMeshOp.Width значение ParameterizeMeshOp.Height = Options.PackingTargetWidth
41 Если (Options.Method == IGeometryProcessing_MeshAutoUV::EAutoUVMethod::UVAtlas)
43   Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::UVAtlas
45 Иначе
45   Если (Options.Method == IGeometryProcessing_MeshAutoUV::EAutoUVMethod::XAtlas)
47     Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::XAtlas
49   Иначе
51     Записывает в ParameterizeMeshOp.Method значение UE::Geometry::EParamOpBackend::PatchBuilder
54 Вызывает ParameterizeMeshOp.CalculateResult(nullptr)
56 Объявляет — TUniquePtr<UE::Geometry::FDynamicMesh3> DynamicMeshWithUVs = ParameterizeMeshOp.ExtractResult();
57 Если (DynamicMeshWithUVs)
63   Объявляет — FDynamicMeshUVOverlay* DynamicMeshUVs = DynamicMeshWithUVs->Attributes()->PrimaryUV();
64   Объявляет — TVertexInstanceAttributesRef<FVector2f> MeshDescriptionUVs = InOutMesh.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
67   Перебор — for (const int DynamicMeshTID : DynamicMeshWithUVs->TriangleIndicesItr())
70     Объявляет — int32 MeshDescriptionTID = MeshDescriptionToDynamicMesh.TriIDMap[DynamicMeshTID];
73     Объявляет — const FIndex3i DynamicMeshTriVIDs = DynamicMeshWithUVs->GetTriangle(DynamicMeshTID);
76     Цикл — for (int Index = 0; Index < 3; ++Index)
79       Объявляет — const int DynamicMeshVID = DynamicMeshTriVIDs[Index];
80       Объявляет — FVector2f UV = DynamicMeshUVs->GetElementAtVertex(DynamicMeshTID, DynamicMeshVID);
83       Объявляет — FVertexInstanceID MeshDescriptionVID = InOutMesh.GetTriangleVertexInstance(MeshDescriptionTID, Index);
84       Вызывает MeshDescriptionUVs.Set(MeshDescriptionVID, UV)
88   Записывает в ResultsOut.ResultCode значение IGeometryProcessing_MeshAutoUV::EResultCode::Success
90 Иначе
92   Записывает в ResultsOut.ResultCode значение IGeometryProcessing_MeshAutoUV::EResultCode::UnknownError
```

<a id="sym-257779"></a>

## UE::Geometry::FApproximateActorsImpl::ConstructOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessing/ApproximateActorsImpl.h, строка 25 · prototype

```
UE_API FOptions UE::Geometry::FApproximateActorsImpl::ConstructOptions(const FMeshApproximationSettings & MeshApproximationSettings)
```

[Разбор связанной реализации](symbols-0258.md#sym-257768)

<a id="sym-257780"></a>

## UE::Geometry::FApproximateActorsImpl::ApproximateActors

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessing/ApproximateActorsImpl.h, строка 27 · prototype

```
UE_API void UE::Geometry::FApproximateActorsImpl::ApproximateActors(const FInput & Input,const FOptions & Options,FResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0258.md#sym-257769)

<a id="sym-257781"></a>

## UE::Geometry::FApproximateActorsImpl::GenerateApproximationForActorSet

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessing/ApproximateActorsImpl.h, строка 33 · prototype

```
UE_API void UE::Geometry::FApproximateActorsImpl::GenerateApproximationForActorSet(const FInput & Input,const FOptions & Options,FResults & ResultsOut)
```

[Разбор связанной реализации](symbols-0258.md#sym-257770)

<a id="sym-257782"></a>

## UE::Geometry::FApproximateActorsImpl::EmitGeneratedMeshAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessing/ApproximateActorsImpl.h, строка 35 · prototype

```
UE_API UStaticMesh * UE::Geometry::FApproximateActorsImpl::EmitGeneratedMeshAsset(const FOptions & Options,FResults & ResultsOut,FDynamicMesh3 * FinalMesh,UMaterialInterface * Material=nullptr,FDynamicMesh3 * DebugMesh=nullptr)
```

[Разбор связанной реализации](symbols-0258.md#sym-257774)

<a id="sym-257783"></a>

## UE::Geometry::FMeshAutoUVImpl::ConstructDefaultOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessing/MeshAutoUVImpl.h, строка 22 · prototype

```
UE_API FOptions UE::Geometry::FMeshAutoUVImpl::ConstructDefaultOptions()
```

[Разбор связанной реализации](symbols-0258.md#sym-257777)

<a id="sym-257784"></a>

## UE::Geometry::FMeshAutoUVImpl::GenerateUVs

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessing/MeshAutoUVImpl.h, строка 24 · prototype

```
UE_API void UE::Geometry::FMeshAutoUVImpl::GenerateUVs(FMeshDescription & InOutMesh,const FOptions & Options,FResults & ResultsOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-257785"></a>

## FGeometryProcessingAdaptersModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessingAdaptersModule.h, строка 19 · prototype

```
void FGeometryProcessingAdaptersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257775)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-257786"></a>

## FGeometryProcessingAdaptersModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/GeometryProcessingAdapters/Public/GeometryProcessingAdaptersModule.h, строка 20 · prototype

```
void FGeometryProcessingAdaptersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0258.md#sym-257776)

<a id="sym-257787"></a>

## AddPivotActorToolLocals::GetPivotBillboard

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 25 · function

```
UBillboardComponent * AddPivotActorToolLocals::GetPivotBillboard(AActor * PivotActor)
```

AST · строки 25–35

```
27 Перебор — for (const TObjectPtr<USceneComponent>& Child : PivotActor->GetRootComponent()->GetAttachChildren())
29   Если (UBillboardComponent* Billboard = Cast<UBillboardComponent>(Child))
31     Возвращает Billboard
34 Возвращает nullptr
```

<a id="sym-257788"></a>

## UAddPivotActorToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 38 · function

```
const FToolTargetTypeRequirements & UAddPivotActorToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 38–44

```
40 Объявляет — static FToolTargetTypeRequirements TypeRequirements( USceneComponentBackedTarget::StaticClass() );
43 Возвращает TypeRequirements
```

<a id="sym-257789"></a>

## UAddPivotActorToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 46 · function

```
bool UAddPivotActorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 46–73

```
48 Объявляет — using namespace AddPivotActorToolLocals;
58 Если (SceneState.SelectedActors.Num() == 1 && ExactCast<AActor>(SceneState.SelectedActors[0]) && GetPivotBillboard(SceneState.SelectedActors[0]))
61   Возвращает true
64 Объявляет — TSet<AActor*> ParentActors;
66 Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, GetTargetRequirements(), [&ParentActors](UActorComponent* Component) { AActor* Actor = Component->GetOwner(); ParentActors.Add(Actor->GetAttachParentActor()); })
72 Возвращает ParentActors.Num() == 1
```

<a id="sym-257790"></a>

## UAddPivotActorToolBuilder::CanBuildTool::__anondf63b3540102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 67 · function

```
UAddPivotActorToolBuilder::CanBuildTool::__anondf63b3540102(UActorComponent* Component)
```

Лямбда AST · строки 67–70

```
67 Захват лямбды — [&ParentActors]
68 Объявляет — AActor* Actor = Component->GetOwner();
69 Вызывает ParentActors.Add(Actor->GetAttachParentActor())
```

<a id="sym-257791"></a>

## UAddPivotActorToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 75 · function

```
UMultiSelectionMeshEditingTool * UAddPivotActorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 75–84

```
77 Объявляет — UAddPivotActorTool* NewTool = NewObject<UAddPivotActorTool>(SceneState.ToolManager);
78 Если (SceneState.SelectedActors.Num() == 1 && ExactCast<AActor>(SceneState.SelectedActors[0]))
80   Вызывает NewTool->SetPivotRepositionMode(SceneState.SelectedActors[0])
83 Возвращает NewTool
```

<a id="sym-257792"></a>

## UAddPivotActorToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 86 · function

```
void UAddPivotActorToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 86–114

```
88 Объявляет — const FToolTargetTypeRequirements& Requirements = GetTargetRequirements();
89 Объявляет — TArray<TObjectPtr<UToolTarget>> Targets;
90 Если (SceneState.SelectedComponents.Num() > 0)
92   Записывает в Targets значение SceneState.TargetManager->BuildAllSelectedTargetable(SceneState, Requirements)
94 Иначе
97   Объявляет — TSet<AActor*> OwningActors;
98   Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, Requirements, [this, &SceneState, &Targets, &Requirements, &OwningActors](UActorComponent* Component) { if (AActor* OwnerActor = Component->GetOwner()) { bool bAlreadyInSet = false; OwningActors.Add(OwnerActor, &bAlreadyInSet); if (!bAlreadyInSet) { Targets.Add(SceneState.TargetManager->BuildTarget(Component, Requirements)); } } })
112 Вызывает NewTool->SetTargets(Targets)
113 Вызывает NewTool->SetWorld(SceneState.World)
```

<a id="sym-257793"></a>

## UAddPivotActorToolBuilder::InitializeNewTool::__anondf63b3540202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 99 · function

```
UAddPivotActorToolBuilder::InitializeNewTool::__anondf63b3540202(UActorComponent* Component)
```

Лямбда AST · строки 99–109

```
98 Захват лямбды — [this, &SceneState, &Targets, &Requirements, &OwningActors]
100 Если (AActor* OwnerActor = Component->GetOwner())
102   Объявляет — bool bAlreadyInSet = false;
103   Вызывает OwningActors.Add(OwnerActor, &bAlreadyInSet)
104   Если (!bAlreadyInSet)
106     Вызывает Targets.Add(SceneState.TargetManager->BuildTarget(Component, Requirements))
```

<a id="sym-257794"></a>

## UAddPivotActorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 116 · function

```
void UAddPivotActorTool::Setup()
```

AST · строки 116–198

```
118 Объявляет — using namespace AddPivotActorToolLocals;
120 Объявляет — FTransform StartTransform = FTransform::Identity;
121 Если (ExistingPivotActor.IsValid())
123   Вызывает SetToolDisplayName(LOCTEXT("ModifyPivotActorToolName", "Modify Pivot Actor"))
125   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartToolEdit", "Modifies the position of the pivot actor while keeping children in place. " "Hold Ctrl to snap to items in scene."), EToolMessageLevel::UserNotification)
130   Записывает в StartTransform значение ExistingPivotActor->GetTransform()
131   Записывает в ExistingPivotOriginalTransform значение StartTransform
134   Объявляет — UBillboardComponent* Billboard = GetPivotBillboard(ExistingPivotActor.Get());
135   Если (ensure(Billboard))
137     Вызывает Billboard->SetVisibility(false)
140 Иначе
142   Вызывает SetToolDisplayName(LOCTEXT("AddPivotActorToolName", "Add Pivot Actor"))
144   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartToolAdd", "Adds an empty actor as the parent of the selected actors. Use gizmo to choose where/how " "the empty actor is placed. Hold Ctrl to snap to items in scene."), EToolMessageLevel::UserNotification)
152   Объявляет — FVector3d StartTranslation = FVector3d::Zero();
153   Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
155     Обновляет StartTranslation операцией += с UE::ToolTarget::GetLocalToWorldTransform(Target).GetTranslation()
157   Обновляет StartTranslation операцией /= с Targets.Num()
159   Вызывает StartTransform.SetTranslation(StartTranslation)
161   Если (Targets.Num() == 1)
163     Вызывает StartTransform.SetRotation(FQuat( UE::ToolTarget::GetLocalToWorldTransform(Targets[0]).GetRotation()))
168 Записывает в TransformProperties значение NewObject<UPivotActorTransformProperties>()
169 Вызывает AddToolPropertySource(TransformProperties)
170 Записывает в TransformProperties->Position значение StartTransform.GetTranslation()
171 Записывает в TransformProperties->Rotation значение StartTransform.GetRotation()
174 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
175 Вызывает TransformProxy->SetTransform(StartTransform)
176 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo( GetToolManager()->GetPairedGizmoManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
179 Вызывает TransformGizmo->SetActiveTarget(TransformProxy, GetToolManager())
180 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UAddPivotActorTool::GizmoTransformChanged)
182 Вызывает GizmoPositionWatcher.Initialize( [this]() { return TransformProperties->Position; }, [this](FVector NewPosition) { UpdateGizmoFromProperties(); }, TransformProperties->Position)
188 Вызывает GizmoRotationWatcher.Initialize( [this]() { return TransformProperties->Rotation; }, [this](FQuat NewRotation) { UpdateGizmoFromProperties(); }, TransformProperties->Rotation)
195 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
196 Вызывает DragAlignmentMechanic->Setup(this)
197 Вызывает DragAlignmentMechanic->AddToGizmo(TransformGizmo)
```

<a id="sym-257795"></a>

## UAddPivotActorTool::Setup::__anondf63b3540302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 183 · function

```
UAddPivotActorTool::Setup::__anondf63b3540302()
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [this]
183 Возвращает TransformProperties->Position
```

<a id="sym-257796"></a>

## UAddPivotActorTool::Setup::__anondf63b3540402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 185 · function

```
UAddPivotActorTool::Setup::__anondf63b3540402(FVector NewPosition)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this]
186 Вызывает UpdateGizmoFromProperties()
```

<a id="sym-257797"></a>

## UAddPivotActorTool::Setup::__anondf63b3540502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 189 · function

```
UAddPivotActorTool::Setup::__anondf63b3540502()
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [this]
189 Возвращает TransformProperties->Rotation
```

<a id="sym-257798"></a>

## UAddPivotActorTool::Setup::__anondf63b3540602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 191 · function

```
UAddPivotActorTool::Setup::__anondf63b3540602(FQuat NewRotation)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [this]
192 Вызывает UpdateGizmoFromProperties()
```

<a id="sym-257799"></a>

## UAddPivotActorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 200 · function

```
void UAddPivotActorTool::OnTick(float DeltaTime)
```

AST · строки 200–204

```
202 Вызывает GizmoPositionWatcher.CheckAndUpdate()
203 Вызывает GizmoRotationWatcher.CheckAndUpdate()
```

<a id="sym-257800"></a>

## UAddPivotActorTool::UpdateGizmoFromProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 206 · function

```
void UAddPivotActorTool::UpdateGizmoFromProperties()
```

AST · строки 206–212

```
208 Если (TransformGizmo)
210   Вызывает TransformGizmo->SetNewGizmoTransform(FTransform(TransformProperties->Rotation, TransformProperties->Position))
```

<a id="sym-257801"></a>

## UAddPivotActorTool::GizmoTransformChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 214 · function

```
void UAddPivotActorTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 214–221

```
216 Записывает в TransformProperties->Position значение Transform.GetTranslation()
217 Записывает в TransformProperties->Rotation значение Transform.GetRotation()
218 Вызывает NotifyOfPropertyChangeByTool(TransformProperties)
219 Вызывает GizmoPositionWatcher.SilentUpdate()
220 Вызывает GizmoRotationWatcher.SilentUpdate()
```

<a id="sym-257802"></a>

## UAddPivotActorTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 223 · function

```
void UAddPivotActorTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 223–333

```
225 Объявляет — using namespace AddPivotActorToolLocals;
227 Если (ExistingPivotActor.IsValid())
230   Объявляет — UBillboardComponent* Billboard = GetPivotBillboard(ExistingPivotActor.Get());
231   Если (Billboard)
233     Вызывает Billboard->SetVisibility(true)
237 Если (ShutdownType == EToolShutdownType::Accept)
239   Если (ExistingPivotActor.IsValid())
241     Объявляет — USceneComponent* PivotComponent = ExistingPivotActor->GetRootComponent();
242     Объявляет — FTransform GizmoTransform = TransformProxy->GetTransform();
244     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MovePivotTransactionName", "Move Pivot Actor"))
248     Объявляет — TArray<USceneComponent*> Children;
249     Вызывает PivotComponent->GetChildrenComponents(false, Children)
250     Объявляет — UBillboardComponent* Billboard = GetPivotBillboard(ExistingPivotActor.Get());
251     Перебор — for (USceneComponent* Child : Children)
253       Если (Child == Billboard)
255         Переходит к следующей итерации — continue;
257       Вызывает Child->Modify()
259       Объявляет — FTransform NewTransform = Child->GetComponentToWorld();
260       Вызывает NewTransform.SetToRelativeTransform(GizmoTransform)
261       Вызывает Child->SetRelativeTransform(NewTransform)
266     Вызывает PivotComponent->Modify()
267     Вызывает PivotComponent->SetWorldTransform(GizmoTransform)
269     Вызывает GetToolManager()->EndUndoTransaction()
272   Иначе
272     Если (ensure(Targets.Num() > 0))
274       Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AddPivotActorTransactionName", "Add Pivot Actor"))
278       Объявляет — UActorFactoryEmptyActor* EmptyActorFactory = NewObject<UActorFactoryEmptyActor>();
279       Объявляет — FAssetData AssetData(EmptyActorFactory->GetDefaultActorClass(FAssetData()));
280       Объявляет — FActorSpawnParameters SpawnParams;
281       Записывает в SpawnParams.Name значение TEXT("PivotActor")
282       Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
283       Объявляет — AActor* NewActor = EmptyActorFactory->CreateActor(AssetData.GetAsset(), TargetWorld->GetCurrentLevel(), TransformProxy->GetTransform(), SpawnParams);
290       Объявляет — EComponentMobility::Type MobilityToUse = EComponentMobility::Movable;
291       Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
293         Объявляет — AActor* TargetActor = UE::ToolTarget::GetTargetActor(Target);
294         Если (TargetActor->GetRootComponent()->Mobility == EComponentMobility::Static)
296           Записывает в MobilityToUse значение EComponentMobility::Static
297           Выходит из ближайшего цикла или switch — break;
300       Вызывает NewActor->GetRootComponent()->SetMobility(MobilityToUse)
304       Объявляет — AActor* TargetActor = UE::ToolTarget::GetTargetActor(Targets[0]);
307       Вызывает NewActor->SetActorLabel(Targets.Num() == 1 ? TargetActor->GetActorLabel() + TEXT("_Pivot") : TEXT("Pivot"))
313       Если (AActor* ParentActor = TargetActor->GetAttachParentActor())
315         Вызывает GEditor->ParentActors(ParentActor, NewActor, NAME_None)
317       Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
319         Записывает в TargetActor значение UE::ToolTarget::GetTargetActor(Target)
320         Вызывает GEditor->ParentActors(NewActor, TargetActor, NAME_None)
322       Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), NewActor)
324       Вызывает GetToolManager()->EndUndoTransaction()
328 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
329 Записывает в TransformProxy значение nullptr
330 Записывает в TransformGizmo значение nullptr
331 Вызывает DragAlignmentMechanic->Shutdown()
332 Вызывает ExistingPivotActor.Reset()
```

<a id="sym-257803"></a>

## UAddPivotActorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/AddPivotActorTool.cpp, строка 335 · function

```
void UAddPivotActorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление DragAlignmentMechanic->Render с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает DragAlignmentMechanic->Render(RenderAPI)
```

<a id="sym-257804"></a>

## GetSceneCaptureConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 47 · function

```
FSceneCaptureConfig GetSceneCaptureConfig(const URenderCaptureProperties & Properties)
```

AST · строки 47–76

```
49 Объявляет — FSceneCaptureConfig Config;
51 Записывает в Config.Flags.bBaseColor значение Properties.bBaseColorMap
52 Записывает в Config.Flags.bWorldNormal значение Properties.bNormalMap
53 Записывает в Config.Flags.bEmissive значение Properties.bEmissiveMap
54 Записывает в Config.Flags.bOpacity значение Properties.bOpacityMap
55 Записывает в Config.Flags.bSubsurfaceColor значение Properties.bSubsurfaceColorMap
56 Записывает в Config.Flags.bDeviceDepth значение Properties.bDeviceDepthMap
65 Записывает в Config.Flags.bCombinedMRS значение Properties.bPackedMRSMap
66 Записывает в Config.Flags.bMetallic значение Properties.bPackedMRSMap ? false : Properties.bMetallicMap
67 Записывает в Config.Flags.bRoughness значение Properties.bPackedMRSMap ? false : Properties.bRoughnessMap
68 Записывает в Config.Flags.bSpecular значение Properties.bPackedMRSMap ? false : Properties.bSpecularMap
70 Записывает в Config.RenderCaptureImageSize значение static_cast<int32>(Properties.Resolution)
71 Записывает в Config.bAntiAliasing значение Properties.bAntiAliasing
72 Записывает в Config.FieldOfViewDegrees значение Properties.CaptureFieldOfView
73 Записывает в Config.NearPlaneDist значение Properties.NearPlaneDist
75 Возвращает Config
```

<a id="sym-257805"></a>

## SetSceneCaptureConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 78 · function

```
void SetSceneCaptureConfig(URenderCaptureProperties & Properties,const FSceneCaptureConfig & Config)
```

AST · строки 78–100

```
80 Записывает в Properties.bBaseColorMap значение Config.Flags.bBaseColor
81 Записывает в Properties.bNormalMap значение Config.Flags.bWorldNormal
82 Записывает в Properties.bEmissiveMap значение Config.Flags.bEmissive
83 Записывает в Properties.bOpacityMap значение Config.Flags.bOpacity
84 Записывает в Properties.bSubsurfaceColorMap значение Config.Flags.bSubsurfaceColor
85 Записывает в Properties.bDeviceDepthMap значение Config.Flags.bDeviceDepth
91 Записывает в Properties.bPackedMRSMap значение Config.Flags.bCombinedMRS
92 Записывает в Properties.bMetallicMap значение Config.Flags.bMetallic
93 Записывает в Properties.bRoughnessMap значение Config.Flags.bRoughness
94 Записывает в Properties.bSpecularMap значение Config.Flags.bSpecular
96 Записывает в Properties.Resolution значение static_cast<EBakeTextureResolution>(Config.RenderCaptureImageSize)
97 Записывает в Properties.bAntiAliasing значение Config.bAntiAliasing
98 Записывает в Properties.CaptureFieldOfView значение Config.FieldOfViewDegrees
99 Записывает в Properties.NearPlaneDist значение Config.NearPlaneDist
```

<a id="sym-257806"></a>

## UBakeRenderCaptureResults::IsEmpty

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 107 · function

```
bool UBakeRenderCaptureResults::IsEmpty() const
```

AST с фрагментами · строки 107–115

```
109 Объявляет — bool bEmpty = true;
110 Вызывает ForEachCaptureType([this, &bEmpty](ERenderCaptureType CaptureType) { bEmpty = bEmpty && (this->operator[](CaptureType) == nullptr); })
114 Возвращает bEmpty
```

<a id="sym-257807"></a>

## UBakeRenderCaptureResults::IsEmpty::__anon450ba5a70102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 111 · function

```
UBakeRenderCaptureResults::IsEmpty::__anon450ba5a70102(ERenderCaptureType CaptureType)
```

Лямбда AST с фрагментами · строки 111–113

```
110 Захват лямбды — [this, &bEmpty]
112 Записывает в bEmpty значение bEmpty && (this->operator[](CaptureType) == nullptr)
```

<a id="sym-257808"></a>

## UBakeRenderCaptureResults::operator []

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 117 · function

```
const TObjectPtr<UTexture2D> & UBakeRenderCaptureResults::operator [](ERenderCaptureType CaptureType) const
```

Границы Ctags · строки 117–146

```
119 Выбор ветви — switch (CaptureType)
121   Ветка ERenderCaptureType::BaseColor
122     Возвращает BaseColorMap
123   Ветка ERenderCaptureType::WorldNormal
124     Возвращает NormalMap
125   Ветка ERenderCaptureType::Roughness
126     Возвращает RoughnessMap
127   Ветка ERenderCaptureType::Metallic
128     Возвращает MetallicMap
129   Ветка ERenderCaptureType::Specular
130     Возвращает SpecularMap
131   Ветка ERenderCaptureType::Emissive
132     Возвращает EmissiveMap
133   Ветка ERenderCaptureType::CombinedMRS
134     Возвращает PackedMRSMap
135   Ветка ERenderCaptureType::Opacity
136     Возвращает OpacityMap
137   Ветка ERenderCaptureType::SubsurfaceColor
138     Возвращает SubsurfaceColorMap
139   Ветка ERenderCaptureType::DeviceDepth
140     Вызывает ensure(DeviceDepthMap == nullptr)
141     Возвращает DeviceDepthMap
142   Ветка default
143     Вызывает ensure(false)
145 Возвращает DeviceDepthMap
```

<a id="sym-257809"></a>

## URenderCaptureProperties::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 148 · function

```
bool URenderCaptureProperties::operator ==(const URenderCaptureProperties & Other) const
```

AST · строки 148–153

```
150 Объявляет — const FSceneCaptureConfig Config = GetSceneCaptureConfig(*this);
151 Объявляет — const FSceneCaptureConfig OtherConfig = GetSceneCaptureConfig(Other);
152 Возвращает Config == OtherConfig
```

<a id="sym-257810"></a>

## URenderCaptureProperties::operator !=

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 155 · function

```
bool URenderCaptureProperties::operator !=(const URenderCaptureProperties & Other) const
```

AST · строки 155–158

```
157 Возвращает !(*this == Other)
```

<a id="sym-257811"></a>

## FRenderCaptureMapBakerOp::CalculateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 187 · prototype

```
void FRenderCaptureMapBakerOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0258.md#sym-257812)

Комментарий исходника

```
Begin TGenericDataOperator interface
```

<a id="sym-257812"></a>

## FRenderCaptureMapBakerOp::CalculateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 192 · function

```
void FRenderCaptureMapBakerOp::CalculateResult(FProgressCancel *)
```

AST · строки 192–223

```
194 Объявляет — FSceneCapturePhotoSetSampler Sampler( SceneCapture.Get(), ValidSampleDepthThreshold, BaseMesh.Get(), BaseMeshSpatial.Get(), BaseMeshTangents.Get());
201 Объявляет — const FImageDimensions TextureDimensions( static_cast<int32>(TextureImageSize), static_cast<int32>(TextureImageSize));
205 Объявляет — FRenderCaptureOcclusionHandler OcclusionHandler(TextureDimensions);
207 Записывает в Result значение MakeRenderCaptureBaker( BaseMesh.Get(), BaseMeshTangents, BaseMeshUVCharts, SceneCapture.Get(), &Sampler, PendingBake, TargetUVLayer, TextureImageSize, SamplesPerPixel, &OcclusionHandler)
220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderCaptureMapBakerOp_CalculateResult_Bake)
221 Вызывает Result->Bake()
```

<a id="sym-257813"></a>

## UBakeRenderCaptureToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 231 · function

```
const FToolTargetTypeRequirements & UBakeRenderCaptureToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 231–240

```
233 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMeshDescriptionProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UStaticMeshBackedTarget::StaticClass(), // FMeshSceneAdapter currently only supports StaticMesh targets UMaterialProvider::StaticClass() });
239 Возвращает TypeRequirements
```

<a id="sym-257814"></a>

## UBakeRenderCaptureToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 242 · function

```
bool UBakeRenderCaptureToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 242–246

```
244 Объявляет — const int32 NumTargets = SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements());
245 Возвращает (NumTargets > 1)
```

<a id="sym-257815"></a>

## UBakeRenderCaptureToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 248 · function

```
UMultiSelectionMeshEditingTool * UBakeRenderCaptureToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 248–251

```
250 Возвращает NewObject<UBakeRenderCaptureTool>(SceneState.ToolManager)
```

<a id="sym-257816"></a>

## UBakeRenderCaptureTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 262 · function

```
void UBakeRenderCaptureTool::Setup()
```

AST · строки 262–390

```
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBakeRenderCaptureTool::Setup)
266 Вызывает Super::Setup()
268 Вызывает UE::ToolTarget::HideSourceObject(Targets[0])
271 Вызывает InitializePreviewMaterials()
274 Записывает в PreviewMesh значение CreateBakePreviewMesh(this, Targets[0], GetTargetWorld())
277 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { TargetMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(); TargetMesh->Copy(Mesh); const FTransformSRT3d BaseToWorld = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]); MeshTransforms::ApplyTransform(*TargetMesh, BaseToWorld, true); // Initialize UV charts TargetMeshUVCharts = MakeShared<TArray<int32>, ESPMode::ThreadSafe>(); FMeshMapBaker::ComputeUVCharts(*TargetMesh, *TargetMeshUVCharts); // Initialize tangents TargetMeshTangents = MakeShared<FMeshTangentsd, ESPMode::ThreadSafe>(TargetMesh.Get()); TargetMeshTangents->CopyTriVertexTangents(*TargetMesh); // Initialize spatial index TargetMeshSpatial = MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(); TargetMeshSpatial->SetMesh(TargetMesh.Get(), true); })
298 Объявляет — const int NumTargets = Targets.Num();
299 Вызывает Actors.Empty(NumTargets - 1)
300 Цикл — for (int Idx = 1; Idx < NumTargets; ++Idx)
302   Если (AActor* Actor = UE::ToolTarget::GetTargetActor(Targets[Idx]))
304     Вызывает Actors.Add(Actor)
308 Объявляет — UToolTarget* Target = Targets[0];
312 Записывает в Settings значение NewObject<UBakeRenderCaptureToolProperties>(this)
313 Вызывает Settings->RestoreProperties(this)
314 Вызывает AddToolPropertySource(Settings)
316 Записывает в Settings->MapPreview значение BaseColorTexParamName
317 Записывает в MapPreviewWatcherIndex значение Settings->WatchProperty(Settings->MapPreview, [this](FString) { UpdateVisualization(); })
318 Вызывает Settings->WatchProperty(Settings->SamplesPerPixel, [this](EBakeTextureSamplesPerPixel) { BakeOpState |= EBakeOpState::Evaluate; })
319 Вызывает Settings->WatchProperty(Settings->TextureSize, [this](EBakeTextureResolution) { BakeOpState |= EBakeOpState::Evaluate; })
320 Вызывает Settings->WatchProperty(Settings->ValidSampleDepthThreshold, [this](float ValidSampleDepthThreshold) { // The depth capture channel is enabled implicitly when the following parameter is greater than 0. // To disable the depth capture we need to set the value to 0. See :EnableDisableDeviceDepthMap RenderCaptureProperties->bDeviceDepthMap = (ValidSampleDepthThreshold > 0); BakeOpState |= EBakeOpState::Evaluate; })
329 Записывает в VisualizationProps значение NewObject<UBakeRenderCaptureVisualizationProperties>(this)
330 Вызывает VisualizationProps->RestoreProperties(this)
331 Вызывает AddToolPropertySource(VisualizationProps)
332 Вызывает VisualizationProps->WatchProperty(VisualizationProps->bPreviewAsMaterial, [this](bool) { UpdateVisualization(); })
334 Записывает в RenderCaptureProperties значение NewObject<URenderCaptureProperties>(this)
335 Вызывает RenderCaptureProperties->RestoreProperties(this)
336 Вызывает AddToolPropertySource(RenderCaptureProperties)
338 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->Resolution, [this](EBakeTextureResolution) { BakeOpState |= EBakeOpState::Evaluate; })
339 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bBaseColorMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
340 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bNormalMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
341 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bMetallicMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
342 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bRoughnessMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
343 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bSpecularMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
344 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bPackedMRSMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
345 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bEmissiveMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
346 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bOpacityMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
347 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bSubsurfaceColorMap, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
348 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->bAntiAliasing, [this](bool) { BakeOpState |= EBakeOpState::Evaluate; })
350 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->CaptureFieldOfView, [this](float) { BakeOpState |= EBakeOpState::Evaluate; })
351 Вызывает RenderCaptureProperties->WatchProperty(RenderCaptureProperties->NearPlaneDist, [this](float) { BakeOpState |= EBakeOpState::Evaluate; })
353 Записывает в InputMeshSettings значение NewObject<UBakeRenderCaptureInputToolProperties>(this)
354 Вызывает InputMeshSettings->RestoreProperties(this)
355 Вызывает AddToolPropertySource(InputMeshSettings)
356 Записывает в InputMeshSettings->TargetStaticMesh значение UE::ToolTarget::GetStaticMeshFromTargetIfAvailable(Target)
357 Вызывает UpdateUVLayerNames(InputMeshSettings->TargetUVLayer, InputMeshSettings->TargetUVLayerNamesList, *TargetMesh)
358 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->TargetUVLayer, [this](FString) { BakeOpState |= EBakeOpState::Evaluate; })
360 Записывает в ResultSettings значение NewObject<UBakeRenderCaptureResults>(this)
361 Вызывает ResultSettings->RestoreProperties(this)
362 Вызывает AddToolPropertySource(ResultSettings)
363 Вызывает SetToolPropertySourceEnabled(ResultSettings, true)
365 Вызывает TargetUVLayerToError.Reset()
369 Цикл — for (int Idx = 1; Idx < NumTargets; ++Idx)
371   Вызывает UE::ToolTarget::HideSourceObject(Targets[Idx])
374 Записывает в SceneCapture значение MakeShared<FSceneCapturePhotoSet>()
377 Записывает в BakeOp значение MakeUnique<TGenericDataBackgroundCompute<FMeshMapBaker>>()
378 Вызывает BakeOp->Setup(this)
379 Вызывает BakeOp->OnResultUpdated.AddLambda([this](const TUniquePtr<FMeshMapBaker>& NewResult) { OnMapsUpdated(NewResult); })
382 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
384 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Bake Render Capture"))
385 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Bake Render Capture. Select Bake Mesh (LowPoly) first, then select Detail Meshes (HiPoly) to bake. Assets will be created on Accept."), EToolMessageLevel::UserNotification)
389 Вызывает GatherAnalytics(BakeAnalytics.MeshSettings)
```

<a id="sym-257817"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 278 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 278–295

```
277 Захват лямбды — [this]
279 Записывает в TargetMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
280 Вызывает TargetMesh->Copy(Mesh)
281 Объявляет — const FTransformSRT3d BaseToWorld = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
282 Вызывает MeshTransforms::ApplyTransform(*TargetMesh, BaseToWorld, true)
285 Записывает в TargetMeshUVCharts значение MakeShared<TArray<int32>, ESPMode::ThreadSafe>()
286 Вызывает FMeshMapBaker::ComputeUVCharts(*TargetMesh, *TargetMeshUVCharts)
289 Записывает в TargetMeshTangents значение MakeShared<FMeshTangentsd, ESPMode::ThreadSafe>(TargetMesh.Get())
290 Вызывает TargetMeshTangents->CopyTriVertexTangents(*TargetMesh)
293 Записывает в TargetMeshSpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>()
294 Вызывает TargetMeshSpatial->SetMesh(TargetMesh.Get(), true)
```

<a id="sym-257818"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 317 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70302(FString)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Вызывает UpdateVisualization()
```

<a id="sym-257819"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 318 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70402(EBakeTextureSamplesPerPixel)
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [this]
318 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257820"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 319 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70502(EBakeTextureResolution)
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [this]
319 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257821"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 321 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70602(float ValidSampleDepthThreshold)
```

Лямбда AST · строки 321–326

```
320 Захват лямбды — [this]
324 Записывает в RenderCaptureProperties->bDeviceDepthMap значение (ValidSampleDepthThreshold > 0)
325 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257822"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 332 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70702(bool)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Вызывает UpdateVisualization()
```

<a id="sym-257823"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 338 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70802(EBakeTextureResolution)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [this]
338 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257824"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 339 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70902(bool)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [this]
339 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257825"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 340 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70a02(bool)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — [this]
340 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257826"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 341 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70b02(bool)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [this]
341 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257827"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 342 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70c02(bool)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — [this]
342 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257828"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 343 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70d02(bool)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [this]
343 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257829"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 344 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70e02(bool)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this]
344 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257830"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a70f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 345 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a70f02(bool)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [this]
345 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257831"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 346 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71002(bool)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — [this]
346 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257832"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 347 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71102(bool)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [this]
347 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257833"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 348 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71202(bool)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257834"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 350 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71302(float)
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — [this]
350 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257835"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 351 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71402(float)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — [this]
351 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257836"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 358 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71502(FString)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [this]
358 Обновляет BakeOpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-257837"></a>

## UBakeRenderCaptureTool::Setup::__anon450ba5a71602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 379 · function

```
UBakeRenderCaptureTool::Setup::__anon450ba5a71602(const TUniquePtr<FMeshMapBaker>& NewResult)
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [this]
379 Вызывает OnMapsUpdated(NewResult)
```

<a id="sym-257838"></a>

## UBakeRenderCaptureTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 396 · function

```
void UBakeRenderCaptureTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 396–424

```
400 Объявляет — const float Brightness = VisualizationProps->Brightness;
401 Объявляет — const FVector BaseColorBrightness(Brightness, Brightness, Brightness);
403 Вызывает PreviewMaterialRC->SetVectorParameterValue(TEXT("Brightness"), BaseColorBrightness)
404 Вызывает PreviewMaterialPackedRC->SetVectorParameterValue(TEXT("Brightness"), BaseColorBrightness)
405 Вызывает PreviewMaterialRC_Subsurface->SetVectorParameterValue(TEXT("Brightness"), BaseColorBrightness)
406 Вызывает PreviewMaterialPackedRC_Subsurface->SetVectorParameterValue(TEXT("Brightness"), BaseColorBrightness)
408 Объявляет — const float EmissiveScale = VisualizationProps->EmissiveScale;
410 Вызывает PreviewMaterialRC->SetScalarParameterValue(TEXT("EmissiveScale"), EmissiveScale)
411 Вызывает PreviewMaterialPackedRC->SetScalarParameterValue(TEXT("EmissiveScale"), EmissiveScale)
412 Вызывает PreviewMaterialRC_Subsurface->SetScalarParameterValue(TEXT("EmissiveScale"), EmissiveScale)
413 Вызывает PreviewMaterialPackedRC_Subsurface->SetScalarParameterValue(TEXT("EmissiveScale"), EmissiveScale)
415 Объявляет — const float SSBrightness = VisualizationProps->SSBrightness;
416 Объявляет — const FVector SubsurfaceColorBrightness(SSBrightness, SSBrightness, SSBrightness);
418 Вызывает PreviewMaterialRC_Subsurface->SetVectorParameterValue(TEXT("BrightnessSubsurface"), SubsurfaceColorBrightness)
419 Вызывает PreviewMaterialPackedRC_Subsurface->SetVectorParameterValue(TEXT("BrightnessSubsurface"), SubsurfaceColorBrightness)
423 Вызывает UpdateResult()
```

<a id="sym-257839"></a>

## UBakeRenderCaptureTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 427 · function

```
void UBakeRenderCaptureTool::OnTick(float DeltaTime)
```

AST · строки 427–439

```
429 Вызывает BakeOp->Tick(DeltaTime)
431 Если (static_cast<bool>(BakeOpState & EBakeOpState::Invalid))
433   Вызывает PreviewMesh->SetOverrideRenderMaterial(ErrorPreviewMaterial)
435 Иначе
435   Если (!CanAccept() && BakeOp->GetElapsedComputeTime() > SecondsBeforeWorkingMaterial)
437     Вызывает PreviewMesh->SetOverrideRenderMaterial(WorkingPreviewMaterial)
```

<a id="sym-257840"></a>

## UBakeRenderCaptureTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 442 · function

```
void UBakeRenderCaptureTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 442–476

```
444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBakeRenderCaptureTool::Shutdown)
446 Вызывает Settings->SaveProperties(this)
447 Вызывает RenderCaptureProperties->SaveProperties(this)
448 Вызывает InputMeshSettings->SaveProperties(this)
449 Вызывает VisualizationProps->SaveProperties(this)
451 Вызывает PreviewMesh->SetVisible(false)
452 Вызывает PreviewMesh->Disconnect()
453 Записывает в PreviewMesh значение nullptr
455 Вызывает BakeOp->Shutdown()
457 Если (ShutdownType == EToolShutdownType::Accept && ResultSettings->IsEmpty() == false)
460   Объявляет — const UPrimitiveComponent* SourceComponent = UE::ToolTarget::GetTargetComponent(Targets[0]);
461   Вызывает CreateAssets(SourceComponent->GetWorld())
465 Вызывает Actors.Empty()
468 Вызывает UE::ToolTarget::ShowSourceObject(Targets[0])
471 Объявляет — const int NumTargets = Targets.Num();
472 Цикл — for (int Idx = 1; Idx < NumTargets; ++Idx)
474   Вызывает UE::ToolTarget::ShowSourceObject(Targets[Idx])
```

<a id="sym-257841"></a>

## UBakeRenderCaptureTool::CreateAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 478 · function

```
void UBakeRenderCaptureTool::CreateAssets(UWorld * SourceWorld)
```

AST · строки 478–698

```
480 Объявляет — const FString BaseName = UE::ToolTarget::GetTargetActor(Targets[0])->GetActorNameOrLabel();
481 Объявляет — const bool bPackedMRS = ResultSettings->PackedMRSMap != nullptr;
482 Объявляет — const bool bSubsurfaceMaterial = ResultSettings->SubsurfaceColorMap || ResultSettings->OpacityMap;
484 Операция — struct FCreateTextureAssetResult { TObjectPtr<UTexture2D> Texture; bool bIsFallbackTexture; }
490 Объявляет — auto CreateTextureAsset = [this, &BaseName, &SourceWorld] ( const FString& TexParamName, FTexture2DBuilder::ETextureType Type, TObjectPtr<UTexture2D> Texture, TObjectPtr<UTexture2D> Fallback, bool bForceFallback, bool bMaterialHasTexture) -> FCreateTextureAssetResult { if (!bMaterialHasTexture) { return {nullptr, false}; } const bool bUseTexture = Texture && !bForceFallback; // See :DeferredPopulateSourceData if (bUseTexture) { FTexture2DBuilder::CopyPlatformDataToSourceData(Texture, Type); } else { FTexture2DBuilder::CopyPlatformDataToSourceData(Fallback, Type); } // TODO The original implementation in ApproximateActors also did the following, see WriteTextureLambda in ApproximateActorsImpl.cpp //if (Type == FTexture2DBuilder::ETextureType::Roughness // || Type == FTexture2DBuilder::ETextureType::Metallic // || Type == FTexture2DBuilder::ETextureType::Specular) //{ // UE::AssetUtils::ConvertToSingleChannel(Texture); //} // We need to save the Fallback textures as well so that the generated Materials can reference them FCreateTextureObjectParams TexParams; TexParams.TargetWorld = SourceWorld; TexParams.BaseName = FString::Printf(TEXT("%s_%s"), *BaseName, *TexParamName); TexParams.GeneratedTransientTexture = bUseTexture ? Texture : Fallback; FCreateTextureObjectResult TexResult = UE::Modeling::CreateTextureObject(GetToolManager(), MoveTemp(TexParams)); ensureMsgf(TexResult.IsOK(), TEXT("Failed to create %s texture"), *TexParamName); TObjectPtr<UTexture2D> TextureAsset = Cast<UTexture2D>(TexResult.NewAsset); ensureMsgf(TextureAsset, TEXT("Unexpected null %s texture"), *TexParamName); return {TextureAsset, bUseTexture == false}; };
538 Объявляет — FCreateTextureAssetResult BaseColorTexture = CreateTextureAsset(BaseColorTexParamName, FTexture2DBuilder::ETextureType::Color, ResultSettings->BaseColorMap, EmptyColorMapWhite, RenderCaptureProperties->bBaseColorMap == false, true);
545 Объявляет — FCreateTextureAssetResult NormalTexture = CreateTextureAsset(NormalTexParamName, FTexture2DBuilder::ETextureType::NormalMap, ResultSettings->NormalMap, EmptyNormalMap, RenderCaptureProperties->bNormalMap == false, true);
552 Объявляет — FCreateTextureAssetResult EmissiveTexture = CreateTextureAsset(EmissiveTexParamName, FTexture2DBuilder::ETextureType::EmissiveHDR, ResultSettings->EmissiveMap, EmptyEmissiveMap, RenderCaptureProperties->bEmissiveMap == false, true);
559 Объявляет — FCreateTextureAssetResult PackedMRSTexture = CreateTextureAsset(PackedMRSTexParamName, FTexture2DBuilder::ETextureType::ColorLinear, ResultSettings->PackedMRSMap, EmptyPackedMRSMap, RenderCaptureProperties->bPackedMRSMap == false, bPackedMRS);
566 Объявляет — FCreateTextureAssetResult RoughnessTexture = CreateTextureAsset(RoughnessTexParamName, FTexture2DBuilder::ETextureType::Roughness, ResultSettings->RoughnessMap, EmptyRoughnessMap, RenderCaptureProperties->bRoughnessMap == false, !bPackedMRS);
573 Объявляет — FCreateTextureAssetResult MetallicTexture = CreateTextureAsset(MetallicTexParamName, FTexture2DBuilder::ETextureType::Metallic, ResultSettings->MetallicMap, EmptyMetallicMap, RenderCaptureProperties->bMetallicMap == false, !bPackedMRS);
580 Объявляет — FCreateTextureAssetResult SpecularTexture = CreateTextureAsset(SpecularTexParamName, FTexture2DBuilder::ETextureType::Specular, ResultSettings->SpecularMap, EmptySpecularMap, RenderCaptureProperties->bSpecularMap == false, !bPackedMRS);
587 Объявляет — FCreateTextureAssetResult OpacityTexture = CreateTextureAsset(OpacityTexParamName, FTexture2DBuilder::ETextureType::ColorLinear, ResultSettings->OpacityMap, EmptyOpacityMap, RenderCaptureProperties->bOpacityMap == false, bSubsurfaceMaterial);
594 Объявляет — FCreateTextureAssetResult SubsurfaceColorTexture = CreateTextureAsset(SubsurfaceColorTexParamName, FTexture2DBuilder::ETextureType::Color, ResultSettings->SubsurfaceColorMap, EmptySubsurfaceColorMap, RenderCaptureProperties->bSubsurfaceColorMap == false, bSubsurfaceMaterial);
616 Объявляет — TObjectPtr<UMaterial> Material;
617 Если (bSubsurfaceMaterial)
619   Записывает в Material значение LoadObject<UMaterial>(nullptr, ResultSettings->PackedMRSMap ? TEXT("/MeshModelingToolsetExp/Materials/FullMaterialBakeOutputSubsurfaceMaterial_PackedMRS") : TEXT("/MeshModelingToolsetExp/Materials/BakeRenderCaptureOutputSubsurfaceMaterial"))
623   Вызывает ensure(Material->GetShadingModels().HasShadingModel(EMaterialShadingModel::MSM_Subsurface))
624   Вызывает ensure(Material->GetBlendMode() == EBlendMode::BLEND_Masked)
626 Иначе
628   Записывает в Material значение LoadObject<UMaterial>(nullptr, ResultSettings->PackedMRSMap ? TEXT("/MeshModelingToolsetExp/Materials/FullMaterialBakeOutputMaterial_PackedMRS") : TEXT("/MeshModelingToolsetExp/Materials/BakeRenderCaptureOutputMaterial"))
633 Если (!ensure(Material))
635   Завершает вызов без значения
638 Объявляет — FCreateMaterialObjectParams MaterialParams;
639 Записывает в MaterialParams.TargetWorld значение SourceWorld
640 Записывает в MaterialParams.BaseName значение FString::Printf(TEXT("%s_Material"), *BaseName)
641 Записывает в MaterialParams.MaterialToDuplicate значение Material
642 Объявляет — const FCreateMaterialObjectResult MaterialResult = UE::Modeling::CreateMaterialObject(GetToolManager(), MoveTemp(MaterialParams));
644 Объявляет — UMaterial* NewMaterial = nullptr;
645 Если (ensure(MaterialResult.ResultCode == ECreateModelingObjectResult::Ok))
647   Записывает в NewMaterial значение CastChecked<UMaterial>(MaterialResult.NewAsset)
650 Если (!ensure(NewMaterial))
652   Завершает вызов без значения
655 Объявляет — const auto TrySetTextureEditorOnly = [this, NewMaterial]( const FString& TextureName, FCreateTextureAssetResult Texture, bool bMaterialHasTexture) { if (bMaterialHasTexture) { FGuid SwitchGuid; bool bUnusedValue = false; const FName SwitchName = FName(TEXT("Enable") + TextureName); if (ensure(NewMaterial->GetStaticSwitchParameterValue(SwitchName, bUnusedValue, SwitchGuid))) { const bool bUseTexture = Texture.bIsFallbackTexture == false; ensure(NewMaterial->SetStaticSwitchParameterValueEditorOnly(SwitchName, bUseTexture, SwitchGuid)); // To eliminate soft references to the textures used by the UMaterialExpressionTextureSampleParameter2D // expressions in the material we duplicated (eg /Engine/EngineResources/DefaultTexture.DefaultTexture) // we need to call this set texture function even if the switch above means it wont be used :( I tried // various (calling ForceRecompileForRendering and using FMaterialUpdateContext) but this was the only // way I could get rid of the references. Removing those references is needed to make the generated // material usable in UEFN: if the material has soft references to those textures we hit data // validation errors when we try to use the material on a mesh uploaded to the client. ensure(NewMaterial->SetTextureParameterValueEditorOnly(FName(TextureName), Texture.Texture)); } } };
683 Вызывает TrySetTextureEditorOnly(BaseColorTexParamName, BaseColorTexture, true)
684 Вызывает TrySetTextureEditorOnly(EmissiveTexParamName, EmissiveTexture, true)
685 Вызывает TrySetTextureEditorOnly(NormalTexParamName, NormalTexture, true)
686 Вызывает TrySetTextureEditorOnly(PackedMRSTexParamName, PackedMRSTexture, bPackedMRS)
687 Вызывает TrySetTextureEditorOnly(MetallicTexParamName, MetallicTexture, !bPackedMRS)
688 Вызывает TrySetTextureEditorOnly(RoughnessTexParamName, RoughnessTexture, !bPackedMRS)
689 Вызывает TrySetTextureEditorOnly(SpecularTexParamName, SpecularTexture, !bPackedMRS)
690 Вызывает TrySetTextureEditorOnly(OpacityTexParamName, OpacityTexture, bSubsurfaceMaterial)
691 Вызывает TrySetTextureEditorOnly(SubsurfaceColorTexParamName, SubsurfaceColorTexture, bSubsurfaceMaterial)
694 Вызывает NewMaterial->PostEditChange()
697 Вызывает RecordAnalytics()
```

<a id="sym-257842"></a>

## UBakeRenderCaptureTool::CreateAssets::__anon450ba5a71702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 497 · function

```
FCreateTextureAssetResult UBakeRenderCaptureTool::CreateAssets::__anon450ba5a71702( const FString& TexParamName, FTexture2DBuilder::ETextureType Type, TObjectPtr<UTexture2D> Texture, TObjectPtr<UTexture2D> Fallback, bool bForceFallback, bool bMaterialHasTexture)
```

Лямбда AST · строки 497–536

```
490 Захват лямбды — [this, &BaseName, &SourceWorld]
498 Если (!bMaterialHasTexture)
500   Возвращает {nullptr, false}
503 Объявляет — const bool bUseTexture = Texture && !bForceFallback;
506 Если (bUseTexture)
508   Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(Texture, Type)
510 Иначе
512   Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(Fallback, Type)
524 Объявляет — FCreateTextureObjectParams TexParams;
525 Записывает в TexParams.TargetWorld значение SourceWorld
526 Записывает в TexParams.BaseName значение FString::Printf(TEXT("%s_%s"), *BaseName, *TexParamName)
527 Записывает в TexParams.GeneratedTransientTexture значение bUseTexture ? Texture : Fallback
529 Объявляет — FCreateTextureObjectResult TexResult = UE::Modeling::CreateTextureObject(GetToolManager(), MoveTemp(TexParams));
530 Вызывает ensureMsgf(TexResult.IsOK(), TEXT("Failed to create %s texture"), *TexParamName)
532 Объявляет — TObjectPtr<UTexture2D> TextureAsset = Cast<UTexture2D>(TexResult.NewAsset);
533 Вызывает ensureMsgf(TextureAsset, TEXT("Unexpected null %s texture"), *TexParamName)
535 Возвращает {TextureAsset, bUseTexture == false}
```

<a id="sym-257843"></a>

## UBakeRenderCaptureTool::CreateAssets::__anon450ba5a71802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 659 · function

```
UBakeRenderCaptureTool::CreateAssets::__anon450ba5a71802( const FString& TextureName, FCreateTextureAssetResult Texture, bool bMaterialHasTexture)
```

Лямбда AST · строки 659–680

```
655 Захват лямбды — [this, NewMaterial]
660 Если (bMaterialHasTexture)
662   Объявляет — FGuid SwitchGuid;
663   Объявляет — bool bUnusedValue = false;
664   Объявляет — const FName SwitchName = FName(TEXT("Enable") + TextureName);
665   Если (ensure(NewMaterial->GetStaticSwitchParameterValue(SwitchName, bUnusedValue, SwitchGuid)))
667     Объявляет — const bool bUseTexture = Texture.bIsFallbackTexture == false;
668     Вызывает ensure(NewMaterial->SetStaticSwitchParameterValueEditorOnly(SwitchName, bUseTexture, SwitchGuid))
677     Вызывает ensure(NewMaterial->SetTextureParameterValueEditorOnly(FName(TextureName), Texture.Texture))
```

<a id="sym-257844"></a>

## UBakeRenderCaptureTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 703 · function

```
bool UBakeRenderCaptureTool::CanAccept() const
```

AST · строки 703–760

```
705 Если ((BakeOpState & EBakeOpState::Invalid) == EBakeOpState::Invalid)
707   Возвращает false
710 Если (RenderCaptureProperties->bBaseColorMap && ResultSettings->BaseColorMap == nullptr)
712   Возвращает false
714 Если (RenderCaptureProperties->bNormalMap && ResultSettings->NormalMap == nullptr)
716   Возвращает false
718 Если (RenderCaptureProperties->bEmissiveMap && ResultSettings->EmissiveMap == nullptr)
720   Возвращает false
722 Если (RenderCaptureProperties->bOpacityMap && ResultSettings->OpacityMap == nullptr)
724   Возвращает false
726 Если (RenderCaptureProperties->bSubsurfaceColorMap && ResultSettings->SubsurfaceColorMap == nullptr)
728   Возвращает false
736 Если (RenderCaptureProperties->bPackedMRSMap)
738   Если (ResultSettings->PackedMRSMap == nullptr)
740     Возвращает false
743 Иначе
745   Если (RenderCaptureProperties->bMetallicMap && ResultSettings->MetallicMap == nullptr)
747     Возвращает false
749   Если (RenderCaptureProperties->bRoughnessMap && ResultSettings->RoughnessMap == nullptr)
751     Возвращает false
753   Если (RenderCaptureProperties->bSpecularMap && ResultSettings->SpecularMap == nullptr)
755     Возвращает false
759 Возвращает true
```

<a id="sym-257845"></a>

## UBakeRenderCaptureTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 764 · function

```
TUniquePtr<TGenericDataOperator<FMeshMapBaker>> UBakeRenderCaptureTool::MakeNewOperator()
```

AST · строки 764–793

```
767 Вызывает check(SceneCapture.IsValid())
769 Объявляет — TUniquePtr<FRenderCaptureMapBakerOp> Op = MakeUnique<FRenderCaptureMapBakerOp>();
770 Записывает в Op->BaseMesh значение TargetMesh
771 Записывает в Op->BaseMeshSpatial значение TargetMeshSpatial
772 Записывает в Op->BaseMeshTangents значение TargetMeshTangents
773 Записывает в Op->BaseMeshUVCharts значение TargetMeshUVCharts
774 Записывает в Op->TargetUVLayer значение InputMeshSettings->GetTargetUVLayerIndex()
775 Записывает в Op->ValidSampleDepthThreshold значение Settings->ValidSampleDepthThreshold
776 Записывает в Op->TextureImageSize значение Settings->TextureSize
777 Записывает в Op->SamplesPerPixel значение Settings->SamplesPerPixel
778 Записывает в Op->SceneCapture значение SceneCapture
780 Вызывает ForEachCaptureType([this, &Op](ERenderCaptureType CaptureType) { using EStatus = FSceneCapturePhotoSet::ECaptureTypeStatus; const bool bComputed = SceneCapture->GetCaptureTypeStatus(CaptureType) == EStatus::Computed; const bool bBaked = (*ResultSettings)[CaptureType] != nullptr; const bool bPendingBake = bComputed && !bBaked; // The BakeRC tool does not bake the DeviceDepth, this channel is queried via the SceneCapture when baking the other channels Op->PendingBake[CaptureType] = (CaptureType == ERenderCaptureType::DeviceDepth ? false : bPendingBake); })
792 Возвращает Op
```

<a id="sym-257846"></a>

## UBakeRenderCaptureTool::MakeNewOperator::__anon450ba5a71902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 781 · function

```
UBakeRenderCaptureTool::MakeNewOperator::__anon450ba5a71902(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 781–790

```
780 Захват лямбды — [this, &Op]
782 Операция — using EStatus = FSceneCapturePhotoSet::ECaptureTypeStatus;
784 Объявляет — const bool bComputed = SceneCapture->GetCaptureTypeStatus(CaptureType) == EStatus::Computed;
785 Объявляет — const bool bBaked = (*ResultSettings)[CaptureType] != nullptr;
786 Объявляет — const bool bPendingBake = bComputed && !bBaked;
789 Записывает в Op->PendingBake[CaptureType] значение (CaptureType == ERenderCaptureType::DeviceDepth ? false : bPendingBake)
```

<a id="sym-257847"></a>

## UBakeRenderCaptureTool::OnMapsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 797 · function

```
void UBakeRenderCaptureTool::OnMapsUpdated(const TUniquePtr<FMeshMapBaker> & NewResult)
```

AST · строки 797–845

```
799 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BakeRenderCaptureTool_Textures_BuildTextures)
801 Объявляет — FRenderCaptureTextures TexturesOut;
802 Вызывает GetTexturesFromRenderCaptureBaker(*NewResult, TexturesOut)
806 Если (TexturesOut.BaseColorMap)
808   Записывает в ResultSettings->BaseColorMap значение TexturesOut.BaseColorMap
810 Если (TexturesOut.NormalMap)
812   Записывает в ResultSettings->NormalMap значение TexturesOut.NormalMap
814 Если (TexturesOut.PackedMRSMap)
816   Записывает в ResultSettings->PackedMRSMap значение TexturesOut.PackedMRSMap
818 Если (TexturesOut.MetallicMap)
820   Записывает в ResultSettings->MetallicMap значение TexturesOut.MetallicMap
822 Если (TexturesOut.RoughnessMap)
824   Записывает в ResultSettings->RoughnessMap значение TexturesOut.RoughnessMap
826 Если (TexturesOut.SpecularMap)
828   Записывает в ResultSettings->SpecularMap значение TexturesOut.SpecularMap
830 Если (TexturesOut.EmissiveMap)
832   Записывает в ResultSettings->EmissiveMap значение TexturesOut.EmissiveMap
834 Если (TexturesOut.OpacityMap)
836   Записывает в ResultSettings->OpacityMap значение TexturesOut.OpacityMap
838 Если (TexturesOut.SubsurfaceColorMap)
840   Записывает в ResultSettings->SubsurfaceColorMap значение TexturesOut.SubsurfaceColorMap
843 Вызывает GatherAnalytics(*NewResult)
844 Вызывает UpdateVisualization()
```

<a id="sym-257848"></a>

## UBakeRenderCaptureTool::ValidTargetMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 847 · function

```
bool UBakeRenderCaptureTool::ValidTargetMeshTangents()
```

AST · строки 847–855

```
849 Если (bCheckTargetMeshTangents)
851   Записывает в bValidTargetMeshTangents значение TargetMeshTangents ? FDynamicMeshTangents(TargetMesh.Get()).HasValidTangents(true) : false
852   Записывает в bCheckTargetMeshTangents значение false
854 Возвращает bValidTargetMeshTangents
```

<a id="sym-257849"></a>

## UBakeRenderCaptureTool::InitializePreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 857 · function

```
void UBakeRenderCaptureTool::InitializePreviewMaterials()
```

AST · строки 857–1009

```
861 Объявляет — constexpr bool bPopulateSourceData = false;
864 Объявляет — FTexture2DBuilder Builder;
865 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::NormalMap, FImageDimensions(16, 16))
866 Вызывает Builder.Commit(bPopulateSourceData)
867 Записывает в EmptyNormalMap значение Builder.GetTexture2D()
871 Объявляет — FTexture2DBuilder Builder;
872 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::Color, FImageDimensions(16, 16))
873 Вызывает Builder.Clear(FColor(0,0,0))
874 Вызывает Builder.Commit(bPopulateSourceData)
875 Записывает в EmptyColorMapBlack значение Builder.GetTexture2D()
879 Объявляет — FTexture2DBuilder Builder;
880 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::Color, FImageDimensions(16, 16))
881 Вызывает Builder.Clear(FColor::White)
882 Вызывает Builder.Commit(bPopulateSourceData)
883 Записывает в EmptyColorMapWhite значение Builder.GetTexture2D()
887 Объявляет — FTexture2DBuilder Builder;
888 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::EmissiveHDR, FImageDimensions(16, 16))
889 Вызывает Builder.Commit(bPopulateSourceData)
890 Записывает в EmptyEmissiveMap значение Builder.GetTexture2D()
894 Объявляет — FTexture2DBuilder Builder;
895 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::ColorLinear, FImageDimensions(16, 16))
898 Вызывает Builder.Clear(FColor::White)
899 Вызывает Builder.Commit(bPopulateSourceData)
900 Записывает в EmptyOpacityMap значение Builder.GetTexture2D()
904 Объявляет — FTexture2DBuilder Builder;
905 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::Color, FImageDimensions(16, 16))
906 Вызывает Builder.Clear(FColor::Black)
907 Вызывает Builder.Commit(bPopulateSourceData)
908 Записывает в EmptySubsurfaceColorMap значение Builder.GetTexture2D()
912 Объявляет — FTexture2DBuilder Builder;
913 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::ColorLinear, FImageDimensions(16, 16))
914 Вызывает Builder.Clear(FColor(0,0,0))
915 Вызывает Builder.Commit(bPopulateSourceData)
916 Записывает в EmptyPackedMRSMap значение Builder.GetTexture2D()
920 Объявляет — FTexture2DBuilder Builder;
921 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::Roughness, FImageDimensions(16, 16))
922 Вызывает Builder.Commit(bPopulateSourceData)
923 Записывает в EmptyRoughnessMap значение Builder.GetTexture2D()
927 Объявляет — FTexture2DBuilder Builder;
928 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::Metallic, FImageDimensions(16, 16))
929 Вызывает Builder.Commit(bPopulateSourceData)
930 Записывает в EmptyMetallicMap значение Builder.GetTexture2D()
934 Объявляет — FTexture2DBuilder Builder;
935 Вызывает Builder.Initialize(FTexture2DBuilder::ETextureType::Specular, FImageDimensions(16, 16))
936 Вызывает Builder.Commit(bPopulateSourceData)
937 Записывает в EmptySpecularMap значение Builder.GetTexture2D()
940 Записывает в WorkingPreviewMaterial значение ToolSetupUtil::GetDefaultWorkingMaterialInstance(GetToolManager())
942 Записывает в ErrorPreviewMaterial значение ToolSetupUtil::GetDefaultErrorMaterial(GetToolManager())
945 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/BakeRenderCapturePreviewMaterial"));
947 Вызывает check(Material)
948 Если (Material != nullptr)
950   Записывает в PreviewMaterialRC значение UMaterialInstanceDynamic::Create(Material, GetToolManager())
951   Вызывает PreviewMaterialRC->SetTextureParameterValue(FName(*BaseColorTexParamName), EmptyColorMapWhite)
952   Вызывает PreviewMaterialRC->SetTextureParameterValue(FName(*RoughnessTexParamName), EmptyRoughnessMap)
953   Вызывает PreviewMaterialRC->SetTextureParameterValue(FName(*MetallicTexParamName), EmptyMetallicMap)
954   Вызывает PreviewMaterialRC->SetTextureParameterValue(FName(*SpecularTexParamName), EmptySpecularMap)
955   Вызывает PreviewMaterialRC->SetTextureParameterValue(FName(*EmissiveTexParamName), EmptyEmissiveMap)
956   Вызывает PreviewMaterialRC->SetTextureParameterValue(FName(*NormalTexParamName), EmptyNormalMap)
961 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/BakeRenderCapturePreviewSubsurfaceMaterial"));
963 Вызывает check(Material)
964 Если (Material != nullptr)
966   Вызывает ensure(Material->GetShadingModels().HasShadingModel(EMaterialShadingModel::MSM_Subsurface))
967   Записывает в PreviewMaterialRC_Subsurface значение UMaterialInstanceDynamic::Create(Material, GetToolManager())
968   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*BaseColorTexParamName), EmptyColorMapWhite)
969   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*RoughnessTexParamName), EmptyRoughnessMap)
970   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*MetallicTexParamName), EmptyMetallicMap)
971   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*SpecularTexParamName), EmptySpecularMap)
972   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*EmissiveTexParamName), EmptyEmissiveMap)
973   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*NormalTexParamName), EmptyNormalMap)
974   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*OpacityTexParamName), EmptyOpacityMap)
975   Вызывает PreviewMaterialRC_Subsurface->SetTextureParameterValue(FName(*SubsurfaceColorTexParamName), EmptySubsurfaceColorMap)
980 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/FullMaterialBakePreviewMaterial_PackedMRS"));
982 Вызывает check(Material)
983 Если (Material != nullptr)
985   Записывает в PreviewMaterialPackedRC значение UMaterialInstanceDynamic::Create(Material, GetToolManager())
986   Вызывает PreviewMaterialPackedRC->SetTextureParameterValue(FName(*BaseColorTexParamName), EmptyColorMapWhite)
987   Вызывает PreviewMaterialPackedRC->SetTextureParameterValue(FName(*PackedMRSTexParamName), EmptyPackedMRSMap)
988   Вызывает PreviewMaterialPackedRC->SetTextureParameterValue(FName(*EmissiveTexParamName), EmptyEmissiveMap)
989   Вызывает PreviewMaterialPackedRC->SetTextureParameterValue(FName(*NormalTexParamName), EmptyNormalMap)
994 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/FullMaterialBakePreviewSubsurfaceMaterial_PackedMRS"));
996 Вызывает check(Material)
997 Если (Material != nullptr)
999   Вызывает ensure(Material->GetShadingModels().HasShadingModel(EMaterialShadingModel::MSM_Subsurface))
1000   Записывает в PreviewMaterialPackedRC_Subsurface значение UMaterialInstanceDynamic::Create(Material, GetToolManager())
1001   Вызывает PreviewMaterialPackedRC_Subsurface->SetTextureParameterValue(FName(*BaseColorTexParamName), EmptyColorMapWhite)
1002   Вызывает PreviewMaterialPackedRC_Subsurface->SetTextureParameterValue(FName(*PackedMRSTexParamName), EmptyPackedMRSMap)
1003   Вызывает PreviewMaterialPackedRC_Subsurface->SetTextureParameterValue(FName(*EmissiveTexParamName), EmptyEmissiveMap)
1004   Вызывает PreviewMaterialPackedRC_Subsurface->SetTextureParameterValue(FName(*NormalTexParamName), EmptyNormalMap)
1005   Вызывает PreviewMaterialPackedRC_Subsurface->SetTextureParameterValue(FName(*OpacityTexParamName), EmptyOpacityMap)
1006   Вызывает PreviewMaterialPackedRC_Subsurface->SetTextureParameterValue(FName(*SubsurfaceColorTexParamName), EmptySubsurfaceColorMap)
```

<a id="sym-257850"></a>

## UBakeRenderCaptureTool::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1013 · function

```
void UBakeRenderCaptureTool::UpdateResult()
```

AST · строки 1013–1221

```
1016 Если (BakeOpState == EBakeOpState::Clean)
1018   Завершает вызов без значения
1022 Вызывает Settings->MapPreviewNamesList.Reset()
1024 Если (RenderCaptureProperties->bBaseColorMap)
1026   Вызывает Settings->MapPreviewNamesList.Add(BaseColorTexParamName)
1028 Если (RenderCaptureProperties->bNormalMap)
1030   Вызывает Settings->MapPreviewNamesList.Add(NormalTexParamName)
1032 Если (RenderCaptureProperties->bPackedMRSMap)
1034   Вызывает Settings->MapPreviewNamesList.Add(PackedMRSTexParamName)
1036 Если (RenderCaptureProperties->bMetallicMap)
1038   Вызывает Settings->MapPreviewNamesList.Add(MetallicTexParamName)
1040 Если (RenderCaptureProperties->bRoughnessMap)
1042   Вызывает Settings->MapPreviewNamesList.Add(RoughnessTexParamName)
1044 Если (RenderCaptureProperties->bSpecularMap)
1046   Вызывает Settings->MapPreviewNamesList.Add(SpecularTexParamName)
1048 Если (RenderCaptureProperties->bEmissiveMap)
1050   Вызывает Settings->MapPreviewNamesList.Add(EmissiveTexParamName)
1052 Если (RenderCaptureProperties->bOpacityMap)
1054   Вызывает Settings->MapPreviewNamesList.Add(OpacityTexParamName)
1056 Если (RenderCaptureProperties->bSubsurfaceColorMap)
1058   Вызывает Settings->MapPreviewNamesList.Add(SubsurfaceColorTexParamName)
1061 Если (Settings->MapPreviewNamesList.IsEmpty())
1064   Записывает в Settings->MapPreview значение TEXT("")
1065   Вызывает Settings->SilentUpdateWatcherAtIndex(MapPreviewWatcherIndex)
1067   Записывает в Settings->bEnableMapPreview значение false
1069 Иначе
1072   Если (Settings->MapPreviewNamesList.Find(Settings->MapPreview) == INDEX_NONE)
1074     Записывает в Settings->MapPreview значение Settings->MapPreviewNamesList[0]
1075     Вызывает Settings->SilentUpdateWatcherAtIndex(MapPreviewWatcherIndex)
1078   Записывает в Settings->bEnableMapPreview значение true
1080 Вызывает NotifyOfPropertyChangeByTool(Settings)
1084 Объявляет — const bool bBakeOpInProgress = BakeOp->GetElapsedComputeTime() > 0.f;
1085 Если (bBakeOpInProgress)
1087   Завершает вызов без значения
1090 Объявляет — FText ErrorMessage;
1093 Объявляет — const int32 TargetUVLayer = InputMeshSettings->GetTargetUVLayerIndex();
1094 Если (FText* Message = TargetUVLayerToError.Find(TargetUVLayer); Message)
1096   Записывает в ErrorMessage значение *Message
1098 Иначе
1100   Объявляет — const auto HasDegenerateUVs = [this] { FDynamicMeshUVOverlay* UVOverlay = TargetMesh->Attributes()->GetUVLayer(InputMeshSettings->GetTargetUVLayerIndex()); FAxisAlignedBox2f Bounds = FAxisAlignedBox2f::Empty(); for (const int Index : UVOverlay->ElementIndicesItr()) { FVector2f UV; UVOverlay->GetElement(Index, UV); Bounds.Contain(UV); } return Bounds.Min == Bounds.Max; };
1113   Если (TargetMesh->Attributes()->GetUVLayer(InputMeshSettings->GetTargetUVLayerIndex()) == nullptr)
1115     Записывает в ErrorMessage значение LOCTEXT("TargetMeshMissingUVs", "The Target Mesh UV layer is missing")
1117   Иначе
1117     Если (HasDegenerateUVs())
1119       Записывает в ErrorMessage значение LOCTEXT("TargetMeshDegenerateUVs", "The Target Mesh UV layer is degenerate")
1121     Иначе
1123       Записывает в ErrorMessage значение FText()
1125   Вызывает TargetUVLayerToError.Add(TargetUVLayer, ErrorMessage)
1129 Если (ErrorMessage.IsEmpty() && RenderCaptureProperties->bNormalMap && ValidTargetMeshTangents() == false)
1131   Записывает в ErrorMessage значение LOCTEXT("TargetMeshMissingTangentSpace", "The Target Mesh is missing a tangent space. Disable Normal Map capture to continue.")
1136 Вызывает GetToolManager()->DisplayMessage(ErrorMessage, EToolMessageLevel::UserWarning)
1138 Объявляет — const bool bIsInvalid = (ErrorMessage.IsEmpty() == false);
1139 Если (bIsInvalid)
1142   Вызывает InvalidateResults(FRenderCaptureTypeFlags::All(true))
1145   Объявляет — const bool bWasValid = static_cast<bool>(BakeOpState & EBakeOpState::Invalid) == false;
1146   Если (bWasValid)
1148     Вызывает UpdateVisualization()
1152   Записывает в BakeOpState значение EBakeOpState::Invalid
1154 Иначе
1156   Объявляет — const FSceneCaptureConfig DesiredConfig = GetSceneCaptureConfig(*RenderCaptureProperties);
1159   Объявляет — FRenderCaptureTypeFlags UpdatedChannels;
1164   Цикл — for (int Idx = 1; Idx < Targets.Num(); ++Idx)
1166     Вызывает UE::ToolTarget::ShowSourceObject(Targets[Idx])
1169   Записывает в UpdatedChannels значение UpdateSceneCapture(*SceneCapture, Actors, DesiredConfig, false)
1172   Цикл — for (int Idx = 1; Idx < Targets.Num(); ++Idx)
1174     Вызывает UE::ToolTarget::HideSourceObject(Targets[Idx])
1177   Объявляет — const FSceneCaptureConfig AchievedConfig = GetSceneCaptureConfig(*SceneCapture);
1178   Вызывает ensure(SceneCapture->Cancelled() == (AchievedConfig != DesiredConfig))
1181   Если (SceneCapture->Cancelled())
1183     Вызывает SetSceneCaptureConfig(*RenderCaptureProperties, AchievedConfig)
1184     Вызывает RenderCaptureProperties->SilentUpdateWatched()
1186     Если (AchievedConfig.Flags.bDeviceDepth == false)
1189       Записывает в Settings->ValidSampleDepthThreshold значение 0.f
1190       Вызывает Settings->SilentUpdateWatched()
1197   Объявляет — const bool bInvalidateAll = ComputedTargetUVLayer != InputMeshSettings->TargetUVLayer || ComputedTextureSize != Settings->TextureSize || ComputedSamplesPerPixel != Settings->SamplesPerPixel || ComputedValidDepthThreshold != Settings->ValidSampleDepthThreshold;
1205   Вызывает InvalidateResults(bInvalidateAll ? FRenderCaptureTypeFlags::All(true) : UpdatedChannels)
1208   Вызывает UpdateVisualization()
1211   Вызывает BakeOp->InvalidateResult()
1212   Записывает в BakeOpState значение EBakeOpState::Clean
1215   Записывает в ComputedTargetUVLayer значение InputMeshSettings->TargetUVLayer
1216   Записывает в ComputedTextureSize значение Settings->TextureSize
1217   Записывает в ComputedSamplesPerPixel значение Settings->SamplesPerPixel
1218   Записывает в ComputedValidDepthThreshold значение Settings->ValidSampleDepthThreshold
```

<a id="sym-257851"></a>

## UBakeRenderCaptureTool::UpdateResult::__anon450ba5a71a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1101 · function

```
UBakeRenderCaptureTool::UpdateResult::__anon450ba5a71a02
```

Лямбда AST · строки 1101–1111

```
1100 Захват лямбды — [this]
1102 Объявляет — FDynamicMeshUVOverlay* UVOverlay = TargetMesh->Attributes()->GetUVLayer(InputMeshSettings->GetTargetUVLayerIndex());
1103 Объявляет — FAxisAlignedBox2f Bounds = FAxisAlignedBox2f::Empty();
1104 Перебор — for (const int Index : UVOverlay->ElementIndicesItr())
1106   Объявляет — FVector2f UV;
1107   Вызывает UVOverlay->GetElement(Index, UV)
1108   Вызывает Bounds.Contain(UV)
1110 Возвращает Bounds.Min == Bounds.Max
```

<a id="sym-257852"></a>

## UBakeRenderCaptureTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1225 · function

```
void UBakeRenderCaptureTool::UpdateVisualization()
```

AST · строки 1225–1276

```
1227 Объявляет — const bool bSubsurfaceMaterial = ResultSettings->SubsurfaceColorMap || ResultSettings->OpacityMap;
1228 Объявляет — const bool bPackedMRS = ResultSettings->PackedMRSMap != nullptr;
1231 Объявляет — TObjectPtr<UMaterialInstanceDynamic> Material = bPackedMRS ? PreviewMaterialPackedRC : PreviewMaterialRC;
1232 Если (bSubsurfaceMaterial)
1234   Записывает в Material значение bPackedMRS ? PreviewMaterialPackedRC_Subsurface : PreviewMaterialRC_Subsurface
1235   Вызывает ensure(Material->GetShadingModels().HasShadingModel(EMaterialShadingModel::MSM_Subsurface))
1236   Вызывает ensure(Material->GetBlendMode() == EBlendMode::BLEND_Masked)
1239 Объявляет — const auto TrySetTexture = [Material, this](const FString& TextureName, TObjectPtr<UTexture2D> Texture, TObjectPtr<UTexture2D> Fallback, bool bMaterialHasTexture) { if (bMaterialHasTexture) { if (VisualizationProps->bPreviewAsMaterial) { Material->SetTextureParameterValue(FName(TextureName), Texture ? Texture : Fallback); } else { if (TextureName == Settings->MapPreview) { Material->SetTextureParameterValue(FName(BaseColorTexParamName), Texture ? Texture : Fallback); } else { Material->SetTextureParameterValue(FName(TextureName), Fallback); } } } };
1262 Вызывает TrySetTexture(BaseColorTexParamName, ResultSettings->BaseColorMap, EmptyColorMapWhite, true)
1263 Вызывает TrySetTexture(EmissiveTexParamName, ResultSettings->EmissiveMap, EmptyEmissiveMap, true)
1264 Вызывает TrySetTexture(NormalTexParamName, ResultSettings->NormalMap, EmptyNormalMap, true)
1265 Вызывает TrySetTexture(PackedMRSTexParamName, ResultSettings->PackedMRSMap, EmptyPackedMRSMap, bPackedMRS)
1266 Вызывает TrySetTexture(RoughnessTexParamName, ResultSettings->RoughnessMap, EmptyRoughnessMap, !bPackedMRS)
1267 Вызывает TrySetTexture(MetallicTexParamName, ResultSettings->MetallicMap, EmptyMetallicMap, !bPackedMRS)
1268 Вызывает TrySetTexture(SpecularTexParamName, ResultSettings->SpecularMap, EmptySpecularMap, !bPackedMRS)
1269 Вызывает TrySetTexture(OpacityTexParamName, ResultSettings->OpacityMap, EmptyOpacityMap, bSubsurfaceMaterial)
1270 Вызывает TrySetTexture(SubsurfaceColorTexParamName, ResultSettings->SubsurfaceColorMap, EmptySubsurfaceColorMap, bSubsurfaceMaterial)
1272 Вызывает Material->SetScalarParameterValue(TEXT("UVChannel"), InputMeshSettings->GetTargetUVLayerIndex())
1273 Вызывает PreviewMesh->SetOverrideRenderMaterial(Material)
1275 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-257853"></a>

## UBakeRenderCaptureTool::UpdateVisualization::__anon450ba5a71b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1241 · function

```
UBakeRenderCaptureTool::UpdateVisualization::__anon450ba5a71b02(const FString& TextureName, TObjectPtr<UTexture2D> Texture, TObjectPtr<UTexture2D> Fallback, bool bMaterialHasTexture)
```

Лямбда AST · строки 1241–1260

```
1240 Захват лямбды — [Material, this]
1242 Если (bMaterialHasTexture)
1244   Если (VisualizationProps->bPreviewAsMaterial)
1246     Вызывает Material->SetTextureParameterValue(FName(TextureName), Texture ? Texture : Fallback)
1248   Иначе
1250     Если (TextureName == Settings->MapPreview)
1252       Вызывает Material->SetTextureParameterValue(FName(BaseColorTexParamName), Texture ? Texture : Fallback)
1254     Иначе
1256       Вызывает Material->SetTextureParameterValue(FName(TextureName), Fallback)
```

<a id="sym-257854"></a>

## UBakeRenderCaptureTool::InvalidateResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1279 · function

```
void UBakeRenderCaptureTool::InvalidateResults(FRenderCaptureTypeFlags Invalidate)
```

AST · строки 1279–1319

```
1283 Если (Invalidate.bBaseColor)
1285   Записывает в ResultSettings->BaseColorMap значение nullptr
1287 Если (Invalidate.bRoughness)
1289   Записывает в ResultSettings->RoughnessMap значение nullptr
1291 Если (Invalidate.bMetallic)
1293   Записывает в ResultSettings->MetallicMap значение nullptr
1295 Если (Invalidate.bSpecular)
1297   Записывает в ResultSettings->SpecularMap значение nullptr
1299 Если (Invalidate.bEmissive)
1301   Записывает в ResultSettings->EmissiveMap значение nullptr
1303 Если (Invalidate.bWorldNormal)
1305   Записывает в ResultSettings->NormalMap значение nullptr
1307 Если (Invalidate.bOpacity)
1309   Записывает в ResultSettings->OpacityMap значение nullptr
1311 Если (Invalidate.bSubsurfaceColor)
1313   Записывает в ResultSettings->SubsurfaceColorMap значение nullptr
1315 Если (Invalidate.bCombinedMRS)
1317   Записывает в ResultSettings->PackedMRSMap значение nullptr
```

<a id="sym-257855"></a>

## UBakeRenderCaptureTool::RecordAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1323 · function

```
void UBakeRenderCaptureTool::RecordAnalytics() const
```

AST · строки 1323–1375

```
1325 Если (FEngineAnalytics::IsAvailable() == false)
1327   Завершает вызов без значения
1330 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1333 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Bake.Duration.Total.Seconds"), BakeAnalytics.TotalBakeDuration))
1334 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Bake.Duration.WriteToImage.Seconds"), BakeAnalytics.WriteToImageDuration))
1335 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Bake.Duration.WriteToGutter.Seconds"), BakeAnalytics.WriteToGutterDuration))
1336 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Bake.Stats.NumSamplePixels"), BakeAnalytics.NumSamplePixels))
1337 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Bake.Stats.NumGutterPixels"), BakeAnalytics.NumGutterPixels))
1340 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Input.TargetMesh.NumTriangles"), BakeAnalytics.MeshSettings.NumTargetMeshTris))
1341 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Input.RenderCapture.NumMeshes"), BakeAnalytics.MeshSettings.NumDetailMesh))
1342 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Input.RenderCapture.NumTriangles"), BakeAnalytics.MeshSettings.NumDetailMeshTris))
1345 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.Image.Width"), static_cast<int32>(Settings->TextureSize)))
1346 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.Image.Height"), static_cast<int32>(Settings->TextureSize)))
1347 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.SamplesPerPixel"), static_cast<int32>(Settings->SamplesPerPixel)))
1348 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.TargetUVLayer"), InputMeshSettings->GetTargetUVLayerIndex()))
1351 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.Image.Width"), static_cast<int32>(RenderCaptureProperties->Resolution)))
1352 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.Image.Height"), static_cast<int32>(RenderCaptureProperties->Resolution)))
1353 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.BaseColorMap.Enabled"), RenderCaptureProperties->bBaseColorMap))
1354 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.NormalMap.Enabled"), RenderCaptureProperties->bNormalMap))
1355 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.MetallicMap.Enabled"), RenderCaptureProperties->bMetallicMap))
1356 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.RoughnessMap.Enabled"), RenderCaptureProperties->bRoughnessMap))
1357 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.SpecularMap.Enabled"), RenderCaptureProperties->bSpecularMap))
1358 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.PackedMRSMap.Enabled"), RenderCaptureProperties->bPackedMRSMap))
1359 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.EmissiveMap.Enabled"), RenderCaptureProperties->bEmissiveMap))
1360 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.OpacityMap.Enabled"), RenderCaptureProperties->bOpacityMap))
1361 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.SubsurfaceColorMap.Enabled"), RenderCaptureProperties->bSubsurfaceColorMap))
1362 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.CaptureFieldOfView"), RenderCaptureProperties->CaptureFieldOfView))
1363 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.RenderCapture.NearPlaneDistance"), RenderCaptureProperties->NearPlaneDist))
1365 Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString(TEXT("Editor.Usage.MeshModelingMode.")) + GetAnalyticsEventName(), Attributes)
1367 Объявляет — constexpr bool bDebugLogAnalytics = false;
1368 Если (bDebugLogAnalytics)
1370   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
1372     Вызывает UE_LOGF(LogGeometry, Log, "[%ls] %ls = %ls", *GetAnalyticsEventName(), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-257856"></a>

## UBakeRenderCaptureTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1378 · function

```
void UBakeRenderCaptureTool::GatherAnalytics(const FMeshMapBaker & Result)
```

AST · строки 1378–1390

```
1380 Если (!FEngineAnalytics::IsAvailable())
1382   Завершает вызов без значения
1385 Записывает в BakeAnalytics.TotalBakeDuration значение Result.BakeAnalytics.TotalBakeDuration
1386 Записывает в BakeAnalytics.WriteToImageDuration значение Result.BakeAnalytics.WriteToImageDuration
1387 Записывает в BakeAnalytics.WriteToGutterDuration значение Result.BakeAnalytics.WriteToGutterDuration
1388 Записывает в BakeAnalytics.NumSamplePixels значение Result.BakeAnalytics.NumSamplePixels
1389 Записывает в BakeAnalytics.NumGutterPixels значение Result.BakeAnalytics.NumGutterPixels
```

<a id="sym-257857"></a>

## UBakeRenderCaptureTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BakeRenderCaptureTool.cpp, строка 1393 · function

```
void UBakeRenderCaptureTool::GatherAnalytics(FBakeAnalytics::FMeshSettings & Data)
```

AST · строки 1393–1420

```
1395 Если (FEngineAnalytics::IsAvailable() == false)
1397   Завершает вызов без значения
1400 Записывает в Data.NumTargetMeshTris значение TargetMesh->TriangleCount()
1401 Записывает в Data.NumDetailMesh значение Actors.Num()
1402 Записывает в Data.NumDetailMeshTris значение 0
1403 Перебор — for (AActor* Actor : Actors)
1405   Вызывает check(Actor != nullptr)
1406   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents;
1407   Вызывает Actor->GetComponents(PrimitiveComponents)
1408   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
1410     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
1412       Если (StaticMeshComponent->GetStaticMesh() != nullptr)
1415         Обновляет Data.NumDetailMeshTris операцией += с StaticMeshComponent->GetStaticMesh()->GetNumTriangles(0)
```

<a id="sym-257858"></a>

## ConvertBrushesToDynamicMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 36 · prototype

```
void ConvertBrushesToDynamicMesh(TArray<ABrush * > & BrushesToConvert,FDynamicMesh3 & OutputMesh,TArray<UMaterialInterface * > & OutputMaterials)
```

[Разбор связанной реализации](symbols-0258.md#sym-257877)

Комментарий исходника

```
Forward declarations of local functions
```

<a id="sym-257859"></a>

## ApplyDynamicMeshBooleanOperation

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 38 · prototype

```
bool ApplyDynamicMeshBooleanOperation(FDynamicMesh3 & MeshA,const FTransformSRT3d & TransformA,const TArray<UMaterialInterface * > & MaterialsA,FDynamicMesh3 & MeshB,const FTransformSRT3d & TransformB,const TArray<UMaterialInterface * > & MaterialsB,FDynamicMesh3 & OutputMesh,FTransformSRT3d & OutputTransform,TArray<UMaterialInterface * > & OutputMaterials,FMeshBoolean::EBooleanOp Operation)
```

[Разбор связанной реализации](symbols-0258.md#sym-257878)

<a id="sym-257860"></a>

## GetBrushGeometryErrorMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 43 · prototype

```
FText GetBrushGeometryErrorMessage(ABrush * Brush)
```

[Разбор связанной реализации](symbols-0258.md#sym-257876)

<a id="sym-257861"></a>

## UBspConversionToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 51 · function

```
bool UBspConversionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–56

```
55 Возвращает true
```

<a id="sym-257862"></a>

## UBspConversionToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 58 · function

```
UInteractiveTool * UBspConversionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 58–63

```
60 Объявляет — UBspConversionTool* NewTool = NewObject<UBspConversionTool>(SceneState.ToolManager);
61 Вызывает NewTool->SetWorld(SceneState.World)
62 Возвращает NewTool
```

<a id="sym-257863"></a>

## UBspConversionToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 68 · function

```
void UBspConversionToolActionPropertySet::PostAction(EBspConversionToolAction Action)
```

AST · строки 68–74

```
70 Если (ParentTool.IsValid())
72   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-257864"></a>

## UBspConversionTool::UBspConversionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 79 · function

```
UBspConversionTool::UBspConversionTool()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-257865"></a>

## UBspConversionTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 83 · function

```
void UBspConversionTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-257866"></a>

## UBspConversionTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 87 · function

```
void UBspConversionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-257867"></a>

## UBspConversionTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 91 · function

```
bool UBspConversionTool::CanAccept() const
```

AST · строки 91–95

```
94 Возвращает bCanAccept
```

<a id="sym-257868"></a>

## UBspConversionTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 97 · function

```
void UBspConversionTool::Setup()
```

AST · строки 97–150

```
99 Вызывает UInteractiveTool::Setup()
102 Записывает в Settings значение NewObject<UBspConversionToolProperties>()
103 Вызывает Settings->RestoreProperties(this)
104 Вызывает AddToolPropertySource(Settings)
106 Записывает в ToolActions значение NewObject<UBspConversionToolActionPropertySet>(this)
107 Вызывает ToolActions->Initialize(this)
108 Вызывает AddToolPropertySource(ToolActions)
110 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Convert BSP"))
112 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Convert geometry brushes (also known as BSP brushes) into a single static mesh."), EToolMessageLevel::UserNotification)
118 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
121 Записывает в bCanAccept значение AtLeastOneValidConversionTarget()
124 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this, "Preview Mesh")
125 Вызывает PreviewMesh->CreateInWorld(TargetWorld, FTransform::Identity)
128 Вызывает PreviewMesh->SetOverrideRenderMaterial(ToolSetupUtil::GetSimpleCustomMaterial(GetToolManager(), FLinearColor(), 0.0f))
129 Вызывает PreviewMesh->EnableWireframe(Settings->bShowPreview)
132 Вызывает USelection::SelectionChangedEvent.AddUObject(this, &UBspConversionTool::OnEditorSelectionChanged)
133 Вызывает GEngine->OnLevelActorListChanged().AddUObject(this, &UBspConversionTool::OnEditorLevelActorListChanged)
134 Вызывает GEngine->OnActorMoved().AddUObject(this, &UBspConversionTool::OnEditorActorMoved)
137 Если (bCanAccept && Settings->bShowPreview)
139   Вызывает CompareAndUpdateConversionTargets()
141   Объявляет — FText ErrorMessage;
143   Записывает в bCanAccept значение ComputeAndUpdatePreviewMesh(&ErrorMessage)
145   Если (!ErrorMessage.IsEmpty())
147     Вызывает GetToolManager()->DisplayMessage(ErrorMessage, EToolMessageLevel::UserWarning)
```

<a id="sym-257869"></a>

## UBspConversionTool::AtLeastOneValidConversionTarget

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 162 · function

```
bool UBspConversionTool::AtLeastOneValidConversionTarget() const
```

AST · строки 162–174

```
164 Цикл — for (FSelectionIterator Iter(*GEditor->GetSelectedActors()); Iter; ++Iter)
166   Объявляет — ABrush* Brush = Cast<ABrush>(*Iter);
167   Если (IsValidConversionTarget(Brush))
169     Возвращает true
173 Возвращает false
```

<a id="sym-257870"></a>

## UBspConversionTool::IsValidConversionTarget

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 180 · function

```
bool UBspConversionTool::IsValidConversionTarget(const ABrush * Brush) const
```

AST · строки 180–185

```
182 Возвращает IsValid(Brush) && (!Brush->IsVolumeBrush() || Settings->bIncludeVolumes) && (Brush->BrushType == EBrushType::Brush_Add || Brush->BrushType == EBrushType::Brush_Subtract)
```

<a id="sym-257871"></a>

## UBspConversionTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 187 · function

```
void UBspConversionTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 187–254

```
189 Если (ShutdownType == EToolShutdownType::Accept)
191   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("BspConversionToolTransactionName", "BSP Conversion"))
196   Если (!Settings->bShowPreview)
198     Вызывает CompareAndUpdateConversionTargets()
199     Объявляет — FText ErrorMessage;
200     Если (!ComputeAndUpdatePreviewMesh(&ErrorMessage))
203       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
206       Вызывает BrushesToDelete.Empty()
211   Если (PreviewMesh->GetMesh()->VertexCount() > 0)
213     Объявляет — TArray<UMaterialInterface*> Materials;
214     Вызывает PreviewMesh->GetMaterials(Materials)
216     Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
217     Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
218     Записывает в NewMeshObjectParams.Transform значение PreviewMesh->GetTransform()
219     Записывает в NewMeshObjectParams.BaseName значение TEXT("BspMesh")
220     Записывает в NewMeshObjectParams.Materials значение Materials
221     Вызывает NewMeshObjectParams.SetMesh(PreviewMesh->GetMesh())
222     Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
223     Если (Result.IsOK() && Result.NewActor != nullptr)
225       Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
231   Перебор — for (ABrush* Brush : BrushesToDelete)
233     Вызывает TargetWorld->EditorDestroyActor(Brush, true)
235   Вызывает GEditor->RebuildAlteredBSP()
237   Вызывает GetToolManager()->EndUndoTransaction()
241 Вызывает PreviewMesh->SetVisible(false)
242 Вызывает PreviewMesh->Disconnect()
243 Записывает в PreviewMesh значение nullptr
246 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
247 Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
248 Вызывает GEngine->OnActorMoved().RemoveAll(this)
251 Вызывает CachedBrushes.Empty()
253 Вызывает Settings->SaveProperties(this)
```

<a id="sym-257872"></a>

## UBspConversionTool::CompareAndUpdateConversionTargets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 265 · function

```
bool UBspConversionTool::CompareAndUpdateConversionTargets()
```

AST · строки 265–311

```
267 Объявляет — TArray<ABrush*> PreviousBrushesToConvert = BrushesToConvert;
268 Вызывает BrushesToConvert.Empty()
269 Вызывает BrushesToDelete.Empty()
273 Объявляет — int NumAdditiveBrushes = 0;
277 Объявляет — auto& LevelActorsInCompositionOrder = TargetWorld->GetCurrentLevel()->Actors;
278 Цикл — for (int i = 0; i < LevelActorsInCompositionOrder.Num(); ++i)
280   Объявляет — ABrush* Brush = Cast<ABrush>(LevelActorsInCompositionOrder[i]);
281   Если (IsValidConversionTarget(Brush) && (Brush->IsSelected() || (!Settings->bExplicitSubtractiveBrushSelection && Brush->BrushType == EBrushType::Brush_Subtract)))
284     Вызывает BrushesToConvert.Add(Brush)
286     Если (Brush->BrushType == EBrushType::Brush_Add)
288       Операция — ++NumAdditiveBrushes
289       Записывает в BrushForPivot значение Brush
292       Если (!Brush->IsVolumeBrush() || Settings->bRemoveConvertedVolumes)
294         Вызывает BrushesToDelete.Add(Brush)
298     Иначе
298       Если (Settings->bRemoveConvertedSubtractiveBrushes && Brush->IsSelected())
300         Вызывает BrushesToDelete.Add(Brush)
305 Если (NumAdditiveBrushes != 1)
307   Записывает в BrushForPivot значение nullptr
310 Возвращает BrushesToConvert != PreviousBrushesToConvert
```

<a id="sym-257873"></a>

## UBspConversionTool::ComputeAndUpdatePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 319 · function

```
bool UBspConversionTool::ComputeAndUpdatePreviewMesh(FText * OutErrorMessage)
```

AST · строки 319–329

```
321 Если (Settings->ConversionMode == EBspConversionMode::CombineFirst)
323   Возвращает CombineThenConvert(OutErrorMessage)
325 Иначе
327   Возвращает ConvertThenCombine(OutErrorMessage)
```

<a id="sym-257874"></a>

## UBspConversionTool::CombineThenConvert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 338 · function

```
bool UBspConversionTool::CombineThenConvert(FText *)
```

AST · строки 338–371

```
340 Если (BrushesToConvert.Num() == 0)
342   Вызывает PreviewMesh->ClearPreview()
343   Возвращает false
346 Объявляет — FDynamicMesh3 OutputMesh;
347 Объявляет — TArray<UMaterialInterface*> OutputMaterials;
348 Вызывает ConvertBrushesToDynamicMesh(BrushesToConvert, OutputMesh, OutputMaterials)
352 Объявляет — FVector3d NewPivot;
353 Если (BrushForPivot)
355   Записывает в NewPivot значение (FVector3d)BrushForPivot->GetTransform().GetLocation()
357 Иначе
359   Записывает в NewPivot значение OutputMesh.GetBounds().Center()
362 Вызывает MeshTransforms::Translate(OutputMesh, -NewPivot)
363 Объявляет — FTransformSRT3d Transform = FTransformSRT3d::Identity();
364 Вызывает Transform.SetTranslation(NewPivot)
366 Вызывает PreviewMesh->UpdatePreview(&OutputMesh)
367 Вызывает PreviewMesh->SetTransform((FTransform)Transform)
368 Вызывает PreviewMesh->SetMaterials(OutputMaterials)
370 Возвращает true
```

<a id="sym-257875"></a>

## UBspConversionTool::ConvertThenCombine

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 382 · function

```
bool UBspConversionTool::ConvertThenCombine(FText * ErrorMessage)
```

AST · строки 382–541

```
384 Если (BrushesToConvert.Num() == 0)
386   Вызывает PreviewMesh->ClearPreview()
387   Возвращает false
392 Объявляет — FDynamicMesh3 MeshStorage[2];
393 Объявляет — FTransformSRT3d TransformStorage[2];
394 Объявляет — TArray<UMaterialInterface*> MaterialArraysStorage[2];
396 Объявляет — FDynamicMesh3* InputMesh = &MeshStorage[0];
397 Объявляет — FDynamicMesh3* OutputMesh = &MeshStorage[1];
399 Объявляет — FTransformSRT3d* InputTransform = &TransformStorage[0];
400 Объявляет — FTransformSRT3d* OutputTransform = &TransformStorage[1];
402 Объявляет — TArray<UMaterialInterface*>* InputMaterials = &MaterialArraysStorage[0];
403 Объявляет — TArray<UMaterialInterface*>* OutputMaterials = &MaterialArraysStorage[1];
409 Объявляет — FDynamicMesh3 NextMesh;
412 Объявляет — FTransformSRT3d NextTransform = FTransformSRT3d::Identity();
416 Объявляет — TArray<UMaterialInterface*> NextMaterials;
419 Объявляет — ABrush* NextBrush = BrushesToConvert[0];
423 Объявляет — TArray<ABrush*> WrappedBrush = { NextBrush };
428 Если (NextBrush->BrushType != EBrushType::Brush_Subtract)
430   Если (Settings->bCacheBrushes && CachedBrushes.Contains(NextBrush))
432     Вызывает OutputMesh->Copy(*CachedBrushes[NextBrush].Key)
433     Записывает в *OutputMaterials значение *CachedBrushes[NextBrush].Value
435   Иначе
437     Вызывает ConvertBrushesToDynamicMesh(WrappedBrush, *OutputMesh, *OutputMaterials)
439     Если (Settings->bCacheBrushes)
441       Вызывает CachedBrushes.Add(NextBrush, FCachedResult(MakeShared<const FDynamicMesh3>(*OutputMesh), MakeShared<const TArray<UMaterialInterface*>>(*OutputMaterials)))
445   Записывает в *OutputTransform значение FTransformSRT3d::Identity()
449 Цикл — for (int i = 1; i < BrushesToConvert.Num(); ++i)
451   Записывает в NextBrush значение BrushesToConvert[i]
453   Вызывает Swap(OutputMesh, InputMesh)
454   Вызывает Swap(OutputTransform, InputTransform)
455   Вызывает Swap(OutputMaterials, InputMaterials)
456   Вызывает OutputMesh->Clear()
458   Объявляет — FMeshBoolean::EBooleanOp Operation = FMeshBoolean::EBooleanOp::Union;
459   Объявляет — bool IsSubtractiveBrush = NextBrush->BrushType == EBrushType::Brush_Subtract;
460   Если (IsSubtractiveBrush)
462     Записывает в Operation значение FMeshBoolean::EBooleanOp::Difference
469     Вызывает NextBrush->Modify(false)
470     Записывает в NextBrush->BrushType значение EBrushType::Brush_Add
474   Если (Settings->bCacheBrushes && CachedBrushes.Contains(NextBrush))
476     Вызывает NextMesh.Copy(*CachedBrushes[NextBrush].Key)
477     Записывает в NextMaterials значение *CachedBrushes[NextBrush].Value
479   Иначе
481     Записывает в WrappedBrush[0] значение NextBrush
484     Вызывает ConvertBrushesToDynamicMesh(WrappedBrush, NextMesh, NextMaterials)
486     Если (Settings->bCacheBrushes)
488       Вызывает CachedBrushes.Add(NextBrush, FCachedResult(MakeShared<const FDynamicMesh3>(NextMesh), MakeShared<const TArray<UMaterialInterface*>>(NextMaterials)))
494   Объявляет — bool bSuccess = true;
495   Если (IsSubtractiveBrush)
497     Записывает в bSuccess значение ApplyDynamicMeshBooleanOperation( *InputMesh, *InputTransform, *InputMaterials, NextMesh, NextTransform, NextMaterials, *OutputMesh, *OutputTransform, *OutputMaterials, Operation)
503     Записывает в NextBrush->BrushType значение EBrushType::Brush_Subtract
505   Иначе
510     Записывает в bSuccess значение ApplyDynamicMeshBooleanOperation( NextMesh, NextTransform, NextMaterials, *InputMesh, *InputTransform, *InputMaterials, *OutputMesh, *OutputTransform, *OutputMaterials, Operation)
516   Если (!bSuccess)
518     Вызывает PreviewMesh->ClearPreview()
519     Если (ErrorMessage)
521       Записывает в *ErrorMessage значение GetBrushGeometryErrorMessage(NextBrush)
523     Возвращает false
528 Если (BrushForPivot)
530   Объявляет — FVector3d BrushTranslation = (FVector3d)BrushForPivot->GetTransform().GetLocation();
531   Вызывает MeshTransforms::Translate(*OutputMesh, OutputTransform->GetTranslation() - BrushTranslation)
532   Вызывает OutputTransform->SetTranslation(BrushTranslation)
536 Вызывает PreviewMesh->UpdatePreview(OutputMesh)
537 Вызывает PreviewMesh->SetTransform((FTransform)(*OutputTransform))
538 Вызывает PreviewMesh->SetMaterials(*OutputMaterials)
540 Возвращает true
```

<a id="sym-257876"></a>

## GetBrushGeometryErrorMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 543 · function

```
FText GetBrushGeometryErrorMessage(ABrush * Brush)
```

AST · строки 543–551

```
545 Возвращает FText::Format(LOCTEXT("ConvertThenCombineInvalidGeometryError", "Failed attempting the \"Convert, then Combine\" path while trying to compose brush \"{0}\" with " "previous results. Try using \"Combine, then Convert\" to convert, then use MeshInspector to look " "for problematic areas around that brush."), // Brush->GetActorLabel is an editor-only call FText::FromString(Brush->GetActorLabel()))
```

<a id="sym-257877"></a>

## ConvertBrushesToDynamicMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 554 · function

```
void ConvertBrushesToDynamicMesh(TArray<ABrush * > & BrushesToConvert,FDynamicMesh3 & OutputMesh,TArray<UMaterialInterface * > & OutputMaterials)
```

AST · строки 554–585

```
559 Объявляет — UModel* TempModel = NewObject<UModel>();
560 Вызывает TempModel->Initialize(nullptr)
561 Вызывает GEditor->RebuildModelFromBrushes(BrushesToConvert, TempModel)
562 Вызывает GEditor->bspBuildFPolys(TempModel, true, 0)
565 Объявляет — FMeshDescription MeshDescription;
566 Объявляет — FStaticMeshAttributes StaticMeshAttributes(MeshDescription);
567 Вызывает StaticMeshAttributes.Register()
569 Объявляет — TArray<FStaticMaterial> Materials;
572 Вызывает GetBrushMesh(nullptr, TempModel, MeshDescription, Materials)
575 Вызывает OutputMaterials.Empty()
576 Перебор — for (FStaticMaterial Material : Materials)
578   Вызывает OutputMaterials.Add(Material.MaterialInterface)
582 Вызывает OutputMesh.Clear()
583 Объявляет — FMeshDescriptionToDynamicMesh Converter;
584 Вызывает Converter.Convert(&MeshDescription, OutputMesh)
```

<a id="sym-257878"></a>

## ApplyDynamicMeshBooleanOperation

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 587 · function

```
bool ApplyDynamicMeshBooleanOperation(FDynamicMesh3 & MeshA,const FTransformSRT3d & TransformA,const TArray<UMaterialInterface * > & MaterialsA,FDynamicMesh3 & MeshB,const FTransformSRT3d & TransformB,const TArray<UMaterialInterface * > & MaterialsB,FDynamicMesh3 & OutputMesh,FTransformSRT3d & OutputTransform,TArray<UMaterialInterface * > & OutputMaterials,FMeshBoolean::EBooleanOp Operation)
```

AST · строки 587–645

```
595 Вызывает MeshA.EnableAttributes()
596 Вызывает MeshA.Attributes()->EnableMaterialID()
597 Вызывает MeshB.EnableAttributes()
598 Вызывает MeshB.Attributes()->EnableMaterialID()
603 Объявляет — TMap<UMaterialInterface*, int> SeenMaterials;
606 Записывает в OutputMaterials значение MaterialsA
607 Цикл — for (int i = 0; i < OutputMaterials.Num(); ++i)
609   Вызывает SeenMaterials.Add(OutputMaterials[i], i)
614 Объявляет — TArray<int> MaterialBRemap;
615 Перебор — for (UMaterialInterface* Mat : MaterialsB)
617   Объявляет — int NewMatIndex;
618   Объявляет — int* FoundMatIdx = SeenMaterials.Find(Mat);
619   Если (FoundMatIdx)
621     Записывает в NewMatIndex значение *FoundMatIdx
623   Иначе
625     Записывает в NewMatIndex значение OutputMaterials.Add(Mat)
626     Вызывает SeenMaterials.Add(Mat, NewMatIndex)
628   Вызывает MaterialBRemap.Add(NewMatIndex)
632 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = MeshB.Attributes()->GetMaterialID();
633 Перебор — for (int TID : MeshB.TriangleIndicesItr())
635   Вызывает MaterialIDs->SetValue(TID, MaterialBRemap[MaterialIDs->GetValue(TID)])
639 Объявляет — FMeshBoolean BooleanOperation(&MeshA, TransformA, &MeshB, TransformB, &OutputMesh, Operation);
640 Записывает в BooleanOperation.bSimplifyAlongNewEdges значение true
641 Объявляет — bool bSuccess = BooleanOperation.Compute();
642 Записывает в OutputTransform значение BooleanOperation.ResultTransform
644 Возвращает bSuccess
```

<a id="sym-257879"></a>

## UBspConversionTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 650 · function

```
void UBspConversionTool::RequestAction(EBspConversionToolAction ActionType)
```

AST · строки 650–656

```
652 Если (PendingAction == EBspConversionToolAction::NoAction)
654   Записывает в PendingAction значение ActionType
```

<a id="sym-257880"></a>

## UBspConversionTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 658 · function

```
void UBspConversionTool::OnTick(float DeltaTime)
```

AST · строки 658–665

```
660 Если (PendingAction != EBspConversionToolAction::NoAction)
662   Вызывает ApplyAction(PendingAction)
663   Записывает в PendingAction значение EBspConversionToolAction::NoAction
```

<a id="sym-257881"></a>

## UBspConversionTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 667 · function

```
void UBspConversionTool::ApplyAction(EBspConversionToolAction ActionType)
```

AST · строки 667–735

```
669 Выбор ветви — switch (ActionType)
671   Ветка EBspConversionToolAction::SelectAllValidBrushes
673     Объявляет — FScopedTransaction Transaction(LOCTEXT("SelectAllValidBrushes", "Select All Valid Brushes"));
675     Объявляет — FSelectedObjectsChangeList NewSelection;
676     Записывает в NewSelection.ModificationType значение ESelectedObjectsModificationType::Replace
679     Цикл — for (auto Iter(TargetWorld->GetCurrentLevel()->Actors.CreateConstIterator()); Iter; ++Iter)
681       Объявляет — ABrush* Brush = Cast<ABrush>(*Iter);
682       Если (IsValidConversionTarget(Brush))
684         Вызывает NewSelection.Actors.Add(Brush)
688     Вызывает GetToolManager()->RequestSelectionChange(NewSelection)
690     Выходит из ближайшего цикла или switch — break;
691   Ветка EBspConversionToolAction::DeselectVolumes
693     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeselectVolumes", "Deselect Volumes"));
695     Объявляет — FSelectedObjectsChangeList NewSelection;
696     Записывает в NewSelection.ModificationType значение ESelectedObjectsModificationType::Replace
699     Цикл — for (FSelectionIterator Iter(*GEditor->GetSelectedActors()); Iter; ++Iter)
701       Объявляет — AActor* Actor = Cast<AActor>(*Iter);
702       Если (!(Cast<ABrush>(Actor) && Cast<ABrush>(Actor)->IsVolumeBrush()))
704         Вызывает NewSelection.Actors.Add(Actor)
708     Вызывает GetToolManager()->RequestSelectionChange(NewSelection)
710     Выходит из ближайшего цикла или switch — break;
711   Ветка EBspConversionToolAction::DeselectNonValid
713     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeselectNonValid", "Deselect Non-Valid"));
718     Объявляет — FSelectedObjectsChangeList NewSelection;
719     Записывает в NewSelection.ModificationType значение ESelectedObjectsModificationType::Replace
722     Цикл — for (FSelectionIterator Iter(*GEditor->GetSelectedActors()); Iter; ++Iter)
724       Объявляет — ABrush* Brush = Cast<ABrush>(*Iter);
725       Если (IsValidConversionTarget(Brush))
727         Вызывает NewSelection.Actors.Add(Brush)
731     Вызывает GetToolManager()->RequestSelectionChange(NewSelection)
733     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-257882"></a>

## UBspConversionTool::OnEditorSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 749 · function

```
void UBspConversionTool::OnEditorSelectionChanged(UObject * NewSelection)
```

AST · строки 749–781

```
751 Объявляет — USelection* Selection = Cast<USelection>(NewSelection);
752 Если (!Selection)
755   Записывает в bCanAccept значение false
756   Вызывает PreviewMesh->ClearPreview()
757   Вызывает BrushesToConvert.Empty()
758   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
759   Завершает вызов без значения
763 Записывает в bCanAccept значение AtLeastOneValidConversionTarget()
766 Если (!bCanAccept)
769   Вызывает PreviewMesh->ClearPreview()
770   Вызывает BrushesToConvert.Empty()
771   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
773 Иначе
773   Если (Settings->bShowPreview && CompareAndUpdateConversionTargets())
775     Объявляет — FText ErrorMessage;
776     Записывает в bCanAccept значение ComputeAndUpdatePreviewMesh(&ErrorMessage)
779     Вызывает GetToolManager()->DisplayMessage(ErrorMessage, EToolMessageLevel::UserWarning)
```

<a id="sym-257883"></a>

## UBspConversionTool::OnEditorLevelActorListChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 787 · function

```
void UBspConversionTool::OnEditorLevelActorListChanged()
```

AST · строки 787–811

```
793 Записывает в bCanAccept значение AtLeastOneValidConversionTarget()
796 Если (!bCanAccept)
799   Вызывает PreviewMesh->ClearPreview()
800   Вызывает BrushesToConvert.Empty()
801   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
803 Иначе
803   Если (Settings->bShowPreview && CompareAndUpdateConversionTargets())
805     Объявляет — FText ErrorMessage;
806     Записывает в bCanAccept значение ComputeAndUpdatePreviewMesh(&ErrorMessage)
809     Вызывает GetToolManager()->DisplayMessage(ErrorMessage, EToolMessageLevel::UserWarning)
```

<a id="sym-257884"></a>

## UBspConversionTool::OnEditorActorMoved

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 817 · function

```
void UBspConversionTool::OnEditorActorMoved(AActor * Actor)
```

AST · строки 817–839

```
820 Объявляет — ABrush* Brush = Cast<ABrush>(Actor);
821 Если (!Brush)
823   Завершает вызов без значения
827 Если (CachedBrushes.Contains(Brush))
829   Вызывает CachedBrushes.Remove(Brush)
833 Если (bCanAccept && Settings->bShowPreview && BrushesToConvert.Contains(Brush))
835   Объявляет — FText ErrorMessage;
836   Записывает в bCanAccept значение ComputeAndUpdatePreviewMesh()
837   Вызывает GetToolManager()->DisplayMessage(ErrorMessage, EToolMessageLevel::UserWarning)
```

<a id="sym-257885"></a>

## UBspConversionTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/BspConversionTool.cpp, строка 841 · function

```
void UBspConversionTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 841–872

```
844 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UBspConversionToolProperties, bRemoveConvertedSubtractiveBrushes) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UBspConversionToolProperties, bRemoveConvertedVolumes)))
847   Завершает вызов без значения
853 Если (!Settings->bCacheBrushes)
855   Вызывает CachedBrushes.Empty()
858 Записывает в bCanAccept значение AtLeastOneValidConversionTarget()
861 Вызывает PreviewMesh->ClearPreview()
862 Вызывает BrushesToConvert.Empty()
863 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
865 Если (Settings->bShowPreview && bCanAccept)
867   Вызывает CompareAndUpdateConversionTargets()
868   Объявляет — FText ErrorMessage;
869   Записывает в bCanAccept значение ComputeAndUpdatePreviewMesh(&ErrorMessage)
870   Вызывает GetToolManager()->DisplayMessage(ErrorMessage, EToolMessageLevel::UserWarning)
```

<a id="sym-257886"></a>

## FModelingToolsSetActorHiddenInSceneOutliner::FModelingToolsSetActorHiddenInSceneOutliner

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 56 · function

```
FModelingToolsSetActorHiddenInSceneOutliner::FModelingToolsSetActorHiddenInSceneOutliner(AActor * InActor,bool bHidden)
```

AST · строки 56–59

```
58 Объявляет — FSetActorHiddenInSceneOutliner Setter(InActor, bHidden);
```

<a id="sym-257887"></a>

## FModelingToolsSetActorHiddenInSceneOutliner::RefreshOutliner

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 65 · function

```
void FModelingToolsSetActorHiddenInSceneOutliner::RefreshOutliner()
```

AST · строки 65–86

```
67 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
68 Если (!LevelEditorModule)
70   Завершает вызов без значения
73 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
74 Если (!LevelEditor.IsValid())
76   Завершает вызов без значения
79 Перебор — for (TWeakPtr<ISceneOutliner> OutlinerWeak : LevelEditor->GetAllSceneOutliners())
81   Если (TSharedPtr<ISceneOutliner> Outliner = OutlinerWeak.Pin())
83     Вызывает Outliner->FullRefresh()
```

<a id="sym-257888"></a>

## DrawSplineToolLocals::CreateNewSplineInActor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 93 · function

```
USplineComponent * DrawSplineToolLocals::CreateNewSplineInActor(AActor * Actor,bool bTransact=false,bool bSetAsRoot=false)
```

AST · строки 93–126

```
95 Если (!ensure(Actor))
97   Возвращает nullptr
100 Если (bTransact)
102   Вызывает Actor->Modify()
105 Объявляет — FName NewComponentName = *FComponentEditorUtils::GenerateValidVariableName(USplineComponent::StaticClass(), Actor);
107 Объявляет — USplineComponent* Spline = NewObject<USplineComponent>(Actor, USplineComponent::StaticClass(), NewComponentName, bTransact ? RF_Transactional : RF_NoFlags);
110 Если (bSetAsRoot)
112   Вызывает Actor->SetRootComponent(Spline)
114 Иначе
116   Вызывает Spline->SetupAttachment(Actor->GetRootComponent())
119 Вызывает Spline->OnComponentCreated()
120 Вызывает Actor->AddInstanceComponent(Spline)
121 Вызывает Spline->RegisterComponent()
122 Вызывает Spline->ResetRelativeTransform()
123 Вызывает Actor->PostEditChange()
125 Возвращает Spline
```

<a id="sym-257889"></a>

## DrawSplineToolLocals::GetOrCreateTargetSpline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 128 · function

```
USplineComponent * DrawSplineToolLocals::GetOrCreateTargetSpline(AActor * Actor,int32 TargetIndex,bool bTransact=false)
```

AST · строки 128–142

```
130 Если (TargetIndex >= 0)
132   Объявляет — TInlineComponentArray<USplineComponent*> SplineComponents;
133   Вызывает Actor->GetComponents<USplineComponent>(SplineComponents)
134   Если (TargetIndex < SplineComponents.Num())
136     Возвращает SplineComponents[TargetIndex]
141 Возвращает CreateNewSplineInActor(Actor, bTransact)
```

<a id="sym-257890"></a>

## DrawSplineToolLocals::CopySplineToSpline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 144 · function

```
void DrawSplineToolLocals::CopySplineToSpline(const USplineComponent & Source,USplineComponent & Destination,bool bTransact=false)
```

AST · строки 144–173

```
146 Если (bTransact)
148   Вызывает Destination.Modify()
151 Вызывает Destination.ClearSplinePoints()
152 Записывает в Destination.bSplineHasBeenEdited значение true
156 Объявляет — int32 NumSplinePoints = Source.GetNumberOfSplinePoints();
157 Цикл — for (int32 i = 0; i < NumSplinePoints; ++i)
159   Вызывает Destination.AddSplinePoint(Source.GetLocationAtSplinePoint(i, ESplineCoordinateSpace::World), ESplineCoordinateSpace::World, false)
161   Вызывает Destination.SetUpVectorAtSplinePoint(i, Source.GetUpVectorAtSplinePoint(i, ESplineCoordinateSpace::World), ESplineCoordinateSpace::World, false)
163   Вызывает Destination.SetTangentsAtSplinePoint(i, Source.GetArriveTangentAtSplinePoint(i, ESplineCoordinateSpace::World), Source.GetLeaveTangentAtSplinePoint(i, ESplineCoordinateSpace::World), ESplineCoordinateSpace::World, false)
167   Вызывает Destination.SetSplinePointType(i, Source.GetSplinePointType(i), false)
170 Вызывает Destination.SetClosedLoop(Source.IsClosedLoop())
172 Вызывает Destination.UpdateSpline()
```

<a id="sym-257891"></a>

## DrawSplineToolLocals::GetNonzeroTangentScale

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 176 · function

```
float DrawSplineToolLocals::GetNonzeroTangentScale()
```

AST · строки 176–184

```
182 Объявляет — float Scale = FMath::Abs(GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale);
183 Возвращает Scale > 0.0f ? Scale : 0.5f
```

<a id="sym-257892"></a>

## DrawSplineToolLocals::DrawTangent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 189 · function

```
void DrawSplineToolLocals::DrawTangent(const USplineComponent & SplineComp,int32 PointIndex,IToolsContextRenderAPI & RenderAPI)
```

AST · строки 189–213

```
191 Если (!ensure(PointIndex >= 0 && PointIndex < SplineComp.GetNumberOfSplinePoints()))
193   Завершает вызов без значения
196 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI.GetPrimitiveDrawInterface();
198 Объявляет — const float TangentScale = GetNonzeroTangentScale();
199 Объявляет — const float TangentHandleSize = 8.0f + GetDefault<ULevelEditorViewportSettings>()->SplineTangentHandleSizeAdjustment;
201 Объявляет — const FVector Location = SplineComp.GetLocationAtSplinePoint(PointIndex, ESplineCoordinateSpace::World);
202 Объявляет — const FVector LeaveTangent = SplineComp.GetLeaveTangentAtSplinePoint(PointIndex, ESplineCoordinateSpace::World) * TangentScale;
203 Объявляет — const FVector ArriveTangent = SplineComp.bAllowDiscontinuousSpline ? SplineComp.GetArriveTangentAtSplinePoint(PointIndex, ESplineCoordinateSpace::World) * TangentScale : LeaveTangent;
206 Объявляет — FColor Color = FColor::White;
208 Вызывает PDI->DrawLine(Location, Location - ArriveTangent, Color, SDPG_Foreground)
209 Вызывает PDI->DrawLine(Location, Location + LeaveTangent, Color, SDPG_Foreground)
211 Вызывает PDI->DrawPoint(Location + LeaveTangent, Color, TangentHandleSize, SDPG_Foreground)
212 Вызывает PDI->DrawPoint(Location - ArriveTangent, Color, TangentHandleSize, SDPG_Foreground)
```

<a id="sym-257893"></a>

## DrawSplineToolLocals::FSimplePointInsertionChange::FSimplePointInsertionChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 219 · function

```
DrawSplineToolLocals::FSimplePointInsertionChange::FSimplePointInsertionChange(const FVector3d & HitLocationIn,const FVector3d & UpVectorIn)
```

AST · строки 219–223

```
220 Инициализирует — : HitLocation(HitLocationIn) , UpVector(UpVectorIn)
222 Пустое тело функции.
```

<a id="sym-257894"></a>

## DrawSplineToolLocals::FSimplePointInsertionChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 225 · function

```
void DrawSplineToolLocals::FSimplePointInsertionChange::Apply(USplineComponent & Spline)
```

AST · строки 225–230

```
227 Вызывает Spline.AddSplinePoint(HitLocation, ESplineCoordinateSpace::World, false)
228 Объявляет — int32 PointIndex = Spline.GetNumberOfSplinePoints() - 1;
229 Вызывает Spline.SetUpVectorAtSplinePoint(PointIndex, UpVector, ESplineCoordinateSpace::World, true)
```

<a id="sym-257895"></a>

## DrawSplineToolLocals::FSimplePointInsertionChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 231 · function

```
void DrawSplineToolLocals::FSimplePointInsertionChange::Revert(USplineComponent & Spline)
```

AST · строки 231–237

```
233 Если (ensure(Spline.GetNumberOfSplinePoints() > 0))
235   Вызывает Spline.RemoveSplinePoint(Spline.GetNumberOfSplinePoints() - 1, true)
```

<a id="sym-257896"></a>

## DrawSplineToolLocals::FSimplePointInsertionChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 238 · function

```
FString DrawSplineToolLocals::FSimplePointInsertionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FSimplePointInsertionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает TEXT("FSimplePointInsertionChange")
```

<a id="sym-257897"></a>

## DrawSplineToolLocals::FTangentPointInsertionChange::FTangentPointInsertionChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 252 · function

```
DrawSplineToolLocals::FTangentPointInsertionChange::FTangentPointInsertionChange(const FVector3d & HitLocationIn,const FVector3d & UpVectorIn,const FVector3d & TangentIn)
```

AST · строки 252–257

```
253 Инициализирует — : HitLocation(HitLocationIn) , UpVector(UpVectorIn) , Tangent(TangentIn)
256 Пустое тело функции.
```

<a id="sym-257898"></a>

## DrawSplineToolLocals::FTangentPointInsertionChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 259 · function

```
void DrawSplineToolLocals::FTangentPointInsertionChange::Apply(USplineComponent & Spline)
```

AST · строки 259–265

```
261 Вызывает Spline.AddSplinePoint(HitLocation, ESplineCoordinateSpace::World, false)
262 Объявляет — int32 PointIndex = Spline.GetNumberOfSplinePoints() - 1;
263 Вызывает Spline.SetUpVectorAtSplinePoint(PointIndex, UpVector, ESplineCoordinateSpace::World, false)
264 Вызывает Spline.SetTangentAtSplinePoint(PointIndex, Tangent, ESplineCoordinateSpace::World, true)
```

<a id="sym-257899"></a>

## DrawSplineToolLocals::FTangentPointInsertionChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 266 · function

```
void DrawSplineToolLocals::FTangentPointInsertionChange::Revert(USplineComponent & Spline)
```

AST · строки 266–272

```
268 Если (ensure(Spline.GetNumberOfSplinePoints() > 0))
270   Вызывает Spline.RemoveSplinePoint(Spline.GetNumberOfSplinePoints() - 1, true)
```

<a id="sym-257900"></a>

## DrawSplineToolLocals::FTangentPointInsertionChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 273 · function

```
FString DrawSplineToolLocals::FTangentPointInsertionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FTangentPointInsertionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает TEXT("FTangentPointInsertionChange")
```

<a id="sym-257901"></a>

## DrawSplineToolLocals::FStrokeInsertionChange::FStrokeInsertionChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 288 · function

```
DrawSplineToolLocals::FStrokeInsertionChange::FStrokeInsertionChange(const TArray<FVector3d> & HitLocationsIn,const TArray<FVector3d> & UpVectorsIn)
```

AST · строки 288–298

```
289 Инициализирует — : HitLocations(HitLocationsIn) , UpVectors(UpVectorsIn)
292 Если (!ensure(HitLocations.Num() == UpVectors.Num()))
294   Объявляет — int32 Num = FMath::Min(HitLocations.Num(), UpVectors.Num());
295   Вызывает HitLocations.SetNum(Num)
296   Вызывает UpVectors.SetNum(Num)
```

<a id="sym-257902"></a>

## DrawSplineToolLocals::FStrokeInsertionChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 300 · function

```
void DrawSplineToolLocals::FStrokeInsertionChange::Apply(USplineComponent & Spline)
```

AST · строки 300–309

```
302 Цикл — for (int32 i = 0; i < HitLocations.Num(); ++i)
304   Вызывает Spline.AddSplinePoint(HitLocations[i], ESplineCoordinateSpace::World, false)
305   Объявляет — int32 PointIndex = Spline.GetNumberOfSplinePoints() - 1;
306   Вызывает Spline.SetUpVectorAtSplinePoint(PointIndex, UpVectors[i], ESplineCoordinateSpace::World, false)
308 Вызывает Spline.UpdateSpline()
```

<a id="sym-257903"></a>

## DrawSplineToolLocals::FStrokeInsertionChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 310 · function

```
void DrawSplineToolLocals::FStrokeInsertionChange::Revert(USplineComponent & Spline)
```

AST · строки 310–321

```
312 Цикл — for (int32 i = 0; i < HitLocations.Num(); ++i)
314   Если (!ensure(Spline.GetNumberOfSplinePoints() > 0))
316     Выходит из ближайшего цикла или switch — break;
318   Вызывает Spline.RemoveSplinePoint(Spline.GetNumberOfSplinePoints() - 1, false)
320 Вызывает Spline.UpdateSpline()
```

<a id="sym-257904"></a>

## DrawSplineToolLocals::FStrokeInsertionChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 322 · function

```
FString DrawSplineToolLocals::FStrokeInsertionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FStrokeInsertionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает TEXT("FStrokeInsertionChange")
```

<a id="sym-257905"></a>

## UDrawSplineTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 333 · function

```
void UDrawSplineTool::Setup()
```

AST · строки 333–451

```
335 Вызывает UInteractiveTool::Setup()
337 Записывает в Settings значение NewObject<UDrawSplineToolProperties>(this)
338 Вызывает Settings->RestoreProperties(this)
339 Вызывает AddToolPropertySource(Settings)
341 Записывает в Settings->TargetActor значение StartupSelectedActor
343 Вызывает SetToolDisplayName(LOCTEXT("DrawSplineToolName", "Draw Spline"))
344 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("DrawSplineToolDescription", "Draw a spline to replace an existing one or add it to an actor."), EToolMessageLevel::UserNotification)
348 Записывает в PlaneMechanic значение NewObject<UConstructionPlaneMechanic>(this)
349 Вызывает PlaneMechanic->Setup(this)
350 Вызывает PlaneMechanic->Initialize(GetTargetWorld(), FFrame3d(FVector3d::Zero(), FVector3d::UnitX()))
351 Записывает в PlaneMechanic->bShowGrid значение Settings->bHitCustomPlane
352 Записывает в PlaneMechanic->CanUpdatePlaneFunc значение [this] { return Settings->bHitCustomPlane; }
353 Вызывает Settings->WatchProperty(Settings->bHitCustomPlane, [this](bool) { PlaneMechanic->bShowGrid = Settings->bHitCustomPlane; })
357 Записывает в ClickOrDragBehavior значение NewObject<USingleClickOrDragInputBehavior>()
358 Вызывает ClickOrDragBehavior->Initialize(this, this)
359 Вызывает AddInputBehavior(ClickOrDragBehavior)
362 Вызывает PlaneMechanic->UpdateClickPriority(ClickOrDragBehavior->GetPriority().MakeHigher())
364 Вызывает Settings->WatchProperty(Settings->bLoop, [this](bool) { if (ensure(WorkingSpline.IsValid())) { WorkingSpline->SetClosedLoop(Settings->bLoop); bNeedToRerunConstructionScript = true; } })
372 Вызывает TransitionOutputMode()
374 Вызывает Settings->WatchProperty(Settings->OutputMode, [this](EDrawSplineOutputMode) { TransitionOutputMode(); })
377 Записывает в TargetActorWatcherID значение Settings->WatchProperty(Settings->TargetActor, [this](TWeakObjectPtr<AActor>) { // It's possible for the user to use the actor picker to click on our preview, which we don't // want to be pickable via the actor picker... There doesn't currently seem to be a way prevent
		//  that, so for now we'll just catch this case and keep whatever the previous value was. if (Settings->TargetActor == PreviewActor) { Settings->TargetActor = IsValid(PreviousTargetActor) ? PreviousTargetActor : nullptr; Settings->SilentUpdateWatcherAtIndex(TargetActorWatcherID); } if (PreviousTargetActor != Settings->TargetActor) { // Don't set PreviousTargetActor here because it needs to be made visible, etc inside // TransitionOutputMode TransitionOutputMode(); } })
395 Вызывает Settings->WatchProperty(Settings->ExistingSplineIndexToReplace, [this](int32) { TransitionOutputMode(); })
398 Вызывает Settings->WatchProperty(Settings->BlueprintToCreate, [this](TWeakObjectPtr<UBlueprint>) { TransitionOutputMode(); })
401 Вызывает Settings->WatchProperty(Settings->bPreviewUsingActorCopy, [this](bool) { TransitionOutputMode(); })
405 Вызывает Settings->WatchProperty(Settings->bFitToSurface, [this](bool) { RefitToSurface(); })
410 Вызывает Settings->WatchProperty(Settings->MaxNewPoints, [this](int32) { RefitToSurface(); })
415 Вызывает Settings->WatchProperty(Settings->DistanceThreshold, [this](double) { RefitToSurface(); })
420 Вызывает Settings->SilentUpdateWatched()
422 Если (Target)
424   Если (IPersistentDynamicMeshSource* const DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target))
426     Объявляет — UDynamicMesh* const MeshContainer = DynamicMeshSource->GetDynamicMeshContainer();
427     Записывает в ProjectionTarget значение MakeUnique<UE::Geometry::FDynamicMeshAABBTree3>(MeshContainer->GetMeshPtr(), true)
429   Иначе
429     Если (IDynamicMeshProvider* const DynamicMeshProvider = Cast<IDynamicMeshProvider>(Target))
431       Записывает в ProjectionTargetMesh значение MakeUnique<UE::Geometry::FDynamicMesh3>()
432       Вызывает ProjectionTargetMesh->Copy(DynamicMeshProvider->GetDynamicMesh())
433       Записывает в ProjectionTarget значение MakeUnique<UE::Geometry::FDynamicMeshAABBTree3>(ProjectionTargetMesh.Get(), true)
436   Если (ISceneComponentBackedTarget* const PrimitiveToolTarget = Cast<ISceneComponentBackedTarget>(Target))
438     Записывает в MeshTargetTransform значение PrimitiveToolTarget->GetWorldTransform()
440   Иначе
442     Записывает в MeshTargetTransform значение FTransform()
445   Записывает в Settings->bMeshSelected значение true
447 Иначе
449   Записывает в Settings->bMeshSelected значение false
```

<a id="sym-257906"></a>

## UDrawSplineTool::Setup::__anonbcef97590102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 352 · function

```
UDrawSplineTool::Setup::__anonbcef97590102
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Возвращает Settings->bHitCustomPlane
```

<a id="sym-257907"></a>

## UDrawSplineTool::Setup::__anonbcef97590202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 353 · function

```
UDrawSplineTool::Setup::__anonbcef97590202(bool)
```

Лямбда AST · строки 353–355

```
353 Захват лямбды — [this]
354 Записывает в PlaneMechanic->bShowGrid значение Settings->bHitCustomPlane
```

<a id="sym-257908"></a>

## UDrawSplineTool::Setup::__anonbcef97590302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 364 · function

```
UDrawSplineTool::Setup::__anonbcef97590302(bool)
```

Лямбда AST · строки 364–370

```
364 Захват лямбды — [this]
365 Если (ensure(WorkingSpline.IsValid()))
367   Вызывает WorkingSpline->SetClosedLoop(Settings->bLoop)
368   Записывает в bNeedToRerunConstructionScript значение true
```

<a id="sym-257909"></a>

## UDrawSplineTool::Setup::__anonbcef97590402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 374 · function

```
UDrawSplineTool::Setup::__anonbcef97590402(EDrawSplineOutputMode)
```

Лямбда AST · строки 374–376

```
374 Захват лямбды — [this]
375 Вызывает TransitionOutputMode()
```

<a id="sym-257910"></a>

## UDrawSplineTool::Setup::__anonbcef97590502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 377 · function

```
UDrawSplineTool::Setup::__anonbcef97590502(TWeakObjectPtr<AActor>)
```

Лямбда AST · строки 377–394

```
377 Захват лямбды — [this]
381 Если (Settings->TargetActor == PreviewActor)
383   Записывает в Settings->TargetActor значение IsValid(PreviousTargetActor) ? PreviousTargetActor : nullptr
384   Вызывает Settings->SilentUpdateWatcherAtIndex(TargetActorWatcherID)
387 Если (PreviousTargetActor != Settings->TargetActor)
392   Вызывает TransitionOutputMode()
```

<a id="sym-257911"></a>

## UDrawSplineTool::Setup::__anonbcef97590602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 395 · function

```
UDrawSplineTool::Setup::__anonbcef97590602(int32)
```

Лямбда AST · строки 395–397

```
395 Захват лямбды — [this]
396 Вызывает TransitionOutputMode()
```

<a id="sym-257912"></a>

## UDrawSplineTool::Setup::__anonbcef97590702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 398 · function

```
UDrawSplineTool::Setup::__anonbcef97590702(TWeakObjectPtr<UBlueprint>)
```

Лямбда AST · строки 398–400

```
398 Захват лямбды — [this]
399 Вызывает TransitionOutputMode()
```

<a id="sym-257913"></a>

## UDrawSplineTool::Setup::__anonbcef97590802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 401 · function

```
UDrawSplineTool::Setup::__anonbcef97590802(bool)
```

Лямбда AST · строки 401–403

```
401 Захват лямбды — [this]
402 Вызывает TransitionOutputMode()
```

<a id="sym-257914"></a>

## UDrawSplineTool::Setup::__anonbcef97590902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 406 · function

```
UDrawSplineTool::Setup::__anonbcef97590902(bool)
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [this]
407 Вызывает RefitToSurface()
```

<a id="sym-257915"></a>

## UDrawSplineTool::Setup::__anonbcef97590a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 411 · function

```
UDrawSplineTool::Setup::__anonbcef97590a02(int32)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this]
412 Вызывает RefitToSurface()
```

<a id="sym-257916"></a>

## UDrawSplineTool::Setup::__anonbcef97590b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 416 · function

```
UDrawSplineTool::Setup::__anonbcef97590b02(double)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [this]
417 Вызывает RefitToSurface()
```

<a id="sym-257917"></a>

## UDrawSplineTool::TransitionOutputMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 454 · function

```
void UDrawSplineTool::TransitionOutputMode()
```

AST с фрагментами · строки 454–626

```
456 Объявляет — using namespace DrawSplineToolLocals;
465 Объявляет — ITransaction* UndoState = GUndo;
466 Записывает в GUndo значение nullptr
467 Операция — ON_SCOPE_EXIT{ GUndo = UndoState; }
470 Если (PreviousTargetActor)
472   Вызывает PreviousTargetActor->GetRootComponent()->SetVisibility(true, true)
473   Записывает в PreviousTargetActor значение nullptr
475 Если (HiddenSpline.IsValid())
477   Записывает в HiddenSpline->bDrawDebug значение bPreviousSplineVisibility
478   Записывает в HiddenSpline значение nullptr
483 Объявляет — AActor* PreviousPreview = PreviewActor;
484 Объявляет — USplineComponent* PreviousSpline = WorkingSpline.Get();
486 Записывает в PreviewActor значение nullptr
487 Записывает в WorkingSpline значение nullptr
490 Объявляет — auto CreateDuplicatePreviewActor = [this](AActor* Actor) { TArray<AActor*> NewActors; GUnrealEd->DuplicateActors({ Actor }, NewActors, GetWorld()->GetCurrentLevel(), FVector3d::Zero()); if (!ensure(NewActors.Num() > 0)) { return false; } PreviewActor = NewActors[0]; PreviewActor->ClearFlags(RF_Transactional); PreviewActor->SetFlags(RF_Transient); // Make the original invisible PreviousTargetActor = Actor; PreviousTargetActor->GetRootComponent()->SetVisibility(false, true); // Note: unfortunately this won't hide the spline itself as long as the object is selected because that
		//  drawing goes through a different path that doesn't seem to be disableable (unless we deselected // the actor). // Hide this preview from the outliner FModelingToolsSetActorHiddenInSceneOutliner Hider(PreviewActor, true); Hider.RefreshOutliner(); return true; };
518 Объявляет — auto FallbackSplinePlacement = [this]() { FRotator Rotation(0.0f, 0.0f, 0.0f); FActorSpawnParameters SpawnInfo; SpawnInfo.ObjectFlags = RF_Transient; PreviewActor = GetTargetWorld()->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo); USceneComponent* RootComponent = NewObject<USceneComponent>(PreviewActor); PreviewActor->AddOwnedComponent(RootComponent); PreviewActor->SetRootComponent(RootComponent); RootComponent->RegisterComponent(); WorkingSpline = CreateNewSplineInActor(PreviewActor); };
533 Если (!Settings->bPreviewUsingActorCopy)
535   Вызывает FallbackSplinePlacement()
537 Иначе
539   Выбор ветви — switch (Settings->OutputMode)
541     Ветка EDrawSplineOutputMode::EmptyActor
542       Вызывает FallbackSplinePlacement()
543       Выходит из ближайшего цикла или switch — break;
544     Ветка EDrawSplineOutputMode::ExistingActor
546       Если (!Settings->TargetActor.IsValid() || !CreateDuplicatePreviewActor(Settings->TargetActor.Get()))
549         Вызывает FallbackSplinePlacement()
550         Выходит из ближайшего цикла или switch — break;
553       Записывает в WorkingSpline значение GetOrCreateTargetSpline(PreviewActor, Settings->ExistingSplineIndexToReplace)
554       Записывает в bNeedToRerunConstructionScript значение true
555       Выходит из ближайшего цикла или switch — break;
557     Ветка EDrawSplineOutputMode::CreateBlueprint
559       Объявляет — bool bCanCreateActor = Settings->BlueprintToCreate.IsValid() && Settings->BlueprintToCreate->GeneratedClass != nullptr && !Settings->BlueprintToCreate->GeneratedClass->HasAnyClassFlags(CLASS_NotPlaceable | CLASS_Abstract);
563       Если (!bCanCreateActor)
565         Вызывает FallbackSplinePlacement()
566         Выходит из ближайшего цикла или switch — break;
570       Записывает в PreviewActor значение FActorFactoryAssetProxy::AddActorForAsset( Settings->BlueprintToCreate.Get(), /*bSelectActors =*/ false, // Important that we don't use the default (RF_Transactional) here, or else we'll end up // issuing an undo transaction in this call. EObjectFlags::RF_Transient)
576       Если (!PreviewActor)
578         Вызывает FallbackSplinePlacement()
579         Выходит из ближайшего цикла или switch — break;
583       Объявляет — FModelingToolsSetActorHiddenInSceneOutliner Hider(PreviewActor, true);
584       Вызывает Hider.RefreshOutliner()
586       Записывает в WorkingSpline значение GetOrCreateTargetSpline(PreviewActor, Settings->ExistingSplineIndexToReplace)
587       Записывает в bNeedToRerunConstructionScript значение true
588       Выходит из ближайшего цикла или switch — break;
590     Ветка default
591       Вызывает ensure(false)
595 Если (ensure(WorkingSpline.IsValid()))
597   Если (PreviousSpline)
599     Вызывает CopySplineToSpline(*PreviousSpline, *WorkingSpline)
601   Иначе
603     Вызывает WorkingSpline->ClearSplinePoints()
606   Вызывает WorkingSpline->SetClosedLoop(Settings->bLoop)
609   Записывает в WorkingSpline->bSplineHasBeenEdited значение true
612   Если (PreviewActor)
614     Объявляет — TInlineComponentArray<USplineComponent*> SplineComponents;
615     Вызывает PreviewActor->GetComponents<USplineComponent>(SplineComponents)
616     Записывает в SplineRecaptureIndex значение SplineComponents.IndexOfByKey(WorkingSpline.Get())
617     Вызывает ensure(SplineRecaptureIndex >= 0)
622 Если (PreviousPreview)
624   Вызывает PreviousPreview->Destroy()
```

<a id="sym-257918"></a>

## UDrawSplineTool::TransitionOutputMode::__anonbcef97590c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 491 · function

```
UDrawSplineTool::TransitionOutputMode::__anonbcef97590c02(AActor* Actor)
```

Лямбда AST · строки 491–516

```
490 Захват лямбды — [this]
492 Объявляет — TArray<AActor*> NewActors;
493 Вызывает GUnrealEd->DuplicateActors({ Actor }, NewActors, GetWorld()->GetCurrentLevel(), FVector3d::Zero())
494 Если (!ensure(NewActors.Num() > 0))
496   Возвращает false
499 Записывает в PreviewActor значение NewActors[0]
500 Вызывает PreviewActor->ClearFlags(RF_Transactional)
501 Вызывает PreviewActor->SetFlags(RF_Transient)
504 Записывает в PreviousTargetActor значение Actor
505 Вызывает PreviousTargetActor->GetRootComponent()->SetVisibility(false, true)
512 Объявляет — FModelingToolsSetActorHiddenInSceneOutliner Hider(PreviewActor, true);
513 Вызывает Hider.RefreshOutliner()
515 Возвращает true
```

<a id="sym-257919"></a>

## UDrawSplineTool::TransitionOutputMode::__anonbcef97590d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 519 · function

```
UDrawSplineTool::TransitionOutputMode::__anonbcef97590d02()
```

Лямбда AST · строки 519–530

```
518 Захват лямбды — [this]
520 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
521 Объявляет — FActorSpawnParameters SpawnInfo;
522 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
523 Записывает в PreviewActor значение GetTargetWorld()->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo)
524 Объявляет — USceneComponent* RootComponent = NewObject<USceneComponent>(PreviewActor);
525 Вызывает PreviewActor->AddOwnedComponent(RootComponent)
526 Вызывает PreviewActor->SetRootComponent(RootComponent)
527 Вызывает RootComponent->RegisterComponent()
529 Записывает в WorkingSpline значение CreateNewSplineInActor(PreviewActor)
```

<a id="sym-257920"></a>

## UDrawSplineTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 628 · function

```
void UDrawSplineTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 628–679

```
630 Объявляет — using namespace DrawSplineToolLocals;
632 Вызывает LongTransactions.CloseAll(GetToolManager())
634 Вызывает Settings->SaveProperties(this)
636 Если (PreviousTargetActor)
638   Вызывает PreviousTargetActor->GetRootComponent()->SetVisibility(true, true)
639   Записывает в PreviousTargetActor значение nullptr
641 Если (HiddenSpline.IsValid())
643   Записывает в HiddenSpline->bDrawDebug значение bPreviousSplineVisibility
644   Записывает в HiddenSpline значение nullptr
647 Если (ShutdownType == EToolShutdownType::Accept)
649   Если (Settings->bFitToSurface && ProjectionSpline.IsValid())
651     Вызывает WorkingSpline->SetSpline(ProjectionSpline->GetSpline())
654   Если (WorkingSpline.IsValid() && WorkingSpline->GetNumberOfSplinePoints() > 0)
656     Вызывает GenerateAsset()
660 Вызывает PlaneMechanic->Shutdown()
663 Если (WorkingSpline.IsValid())
665   Вызывает WorkingSpline->DestroyComponent()
668 Если (ProjectionSpline.IsValid())
670   Вызывает ProjectionSpline->DestroyComponent()
673 Если (PreviewActor)
675   Вызывает PreviewActor->Destroy()
678 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-257921"></a>

## UDrawSplineTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 681 · function

```
void UDrawSplineTool::GenerateAsset()
```

AST · строки 681–773

```
683 Объявляет — using namespace DrawSplineToolLocals;
684 Объявляет — USplineComponent* OutputSpline = nullptr;
685 Объявляет — auto CreateSplineInEmptyActor = [this, &OutputSpline]() { // Get centroid of spline int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints(); FVector3d Center = FVector3d::Zero(); for (int32 i = 0; i < NumSplinePoints; ++i) { Center += WorkingSpline->GetLocationAtSplinePoint(i, ESplineCoordinateSpace::World); } Center /= NumSplinePoints; // Spawning via a factory is editor-only UActorFactoryEmptyActor* EmptyActorFactory = NewObject<UActorFactoryEmptyActor>(); FAssetData AssetData(EmptyActorFactory->GetDefaultActorClass(FAssetData())); FActorSpawnParameters SpawnParams; SpawnParams.Name = TEXT("Spline"); SpawnParams.NameMode = FActorSpawnParameters::ESpawnActorNameMode::Requested; AActor* NewActor = EmptyActorFactory->CreateActor(AssetData.GetAsset(), TargetWorld->GetCurrentLevel(), FTransform(Center), SpawnParams); // This is also editor-only: it's the label that shows up in the hierarchy FActorLabelUtilities::SetActorLabelUnique(NewActor, TEXT("SplineActor")); UActorComponent* OldRoot = NewActor->GetRootComponent(); OutputSpline = CreateNewSplineInActor(NewActor, true, true); OutputSpline->SetWorldTransform(FTransform(Center)); OldRoot->DestroyComponent(); CopySplineToSpline(*WorkingSpline, *OutputSpline, true); };
718 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DrawSplineTransactionName", "Draw Spline"))
720 Выбор ветви — switch (Settings->OutputMode)
722   Ветка EDrawSplineOutputMode::EmptyActor
723     Вызывает CreateSplineInEmptyActor()
724     Выходит из ближайшего цикла или switch — break;
725   Ветка EDrawSplineOutputMode::ExistingActor
727     Если (!Settings->TargetActor.IsValid())
729       Вызывает CreateSplineInEmptyActor()
730       Выходит из ближайшего цикла или switch — break;
733     Записывает в OutputSpline значение GetOrCreateTargetSpline(Settings->TargetActor.Get(), Settings->ExistingSplineIndexToReplace, true)
734     Вызывает CopySplineToSpline(*WorkingSpline, *OutputSpline, true)
735     Вызывает Settings->TargetActor->RerunConstructionScripts()
736     Выходит из ближайшего цикла или switch — break;
738   Ветка EDrawSplineOutputMode::CreateBlueprint
740     Объявляет — bool bCanCreateActor = Settings->BlueprintToCreate.IsValid()// != nullptr && Settings->BlueprintToCreate->GeneratedClass != nullptr && !Settings->BlueprintToCreate->GeneratedClass->HasAnyClassFlags(CLASS_NotPlaceable | CLASS_Abstract);
744     Если (!bCanCreateActor)
746       Вызывает CreateSplineInEmptyActor()
747       Выходит из ближайшего цикла или switch — break;
751     Объявляет — AActor* NewActor = FActorFactoryAssetProxy::AddActorForAsset( Settings->BlueprintToCreate.Get(), /*bSelectActors =*/ false);
754     Если (!NewActor)
756       Вызывает CreateSplineInEmptyActor()
757       Выходит из ближайшего цикла или switch — break;
760     Записывает в OutputSpline значение GetOrCreateTargetSpline(NewActor, Settings->ExistingSplineIndexToReplace, true)
761     Вызывает CopySplineToSpline(*WorkingSpline, *OutputSpline, true)
762     Вызывает NewActor->RerunConstructionScripts()
763     Выходит из ближайшего цикла или switch — break;
765   Ветка default
766     Вызывает ensure(false)
770 Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), OutputSpline->GetAttachmentRootActor())
772 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-257922"></a>

## UDrawSplineTool::GenerateAsset::__anonbcef97590e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 686 · function

```
UDrawSplineTool::GenerateAsset::__anonbcef97590e02()
```

Лямбда AST · строки 686–716

```
685 Захват лямбды — [this, &OutputSpline]
688 Объявляет — int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
689 Объявляет — FVector3d Center = FVector3d::Zero();
690 Цикл — for (int32 i = 0; i < NumSplinePoints; ++i)
692   Обновляет Center операцией += с WorkingSpline->GetLocationAtSplinePoint(i, ESplineCoordinateSpace::World)
694 Обновляет Center операцией /= с NumSplinePoints
697 Объявляет — UActorFactoryEmptyActor* EmptyActorFactory = NewObject<UActorFactoryEmptyActor>();
698 Объявляет — FAssetData AssetData(EmptyActorFactory->GetDefaultActorClass(FAssetData()));
699 Объявляет — FActorSpawnParameters SpawnParams;
700 Записывает в SpawnParams.Name значение TEXT("Spline")
701 Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
702 Объявляет — AActor* NewActor = EmptyActorFactory->CreateActor(AssetData.GetAsset(), TargetWorld->GetCurrentLevel(), FTransform(Center), SpawnParams);
708 Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, TEXT("SplineActor"))
710 Объявляет — UActorComponent* OldRoot = NewActor->GetRootComponent();
711 Записывает в OutputSpline значение CreateNewSplineInActor(NewActor, true, true)
712 Вызывает OutputSpline->SetWorldTransform(FTransform(Center))
713 Вызывает OldRoot->DestroyComponent()
715 Вызывает CopySplineToSpline(*WorkingSpline, *OutputSpline, true)
```

<a id="sym-257923"></a>

## UDrawSplineTool::RefitToSurface

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 775 · function

```
void UDrawSplineTool::RefitToSurface()
```

AST · строки 775–801

```
777 Если (Settings->bFitToSurface && ProjectionTarget)
779   Объявляет — const FInterpCurveVector& Curve = WorkingSpline->GetSplinePointsPosition();
780   Объявляет — FInterpCurveVector NewCurve;
781   Вызывает SplineUtil::ProjectSplineToSurface(NewCurve, Curve, *ProjectionTarget, WorkingSpline->GetComponentTransform(), MeshTargetTransform, Settings->DistanceThreshold, Settings->MaxNewPoints)
783   Если (!ProjectionSpline.IsValid())
785     Записывает в ProjectionSpline значение DrawSplineToolLocals::CreateNewSplineInActor(PreviewActor)
788   Объявляет — TArray<FVector> ProjectedPoints;
789   Перебор — for (FInterpCurvePointVector NewPoint : NewCurve.Points)
791     Вызывает ProjectedPoints.Add(NewPoint.OutVal)
794   Вызывает ProjectionSpline->SetSplinePoints(ProjectedPoints, ESplineCoordinateSpace::World, /*bUpdateSpline = */ true)
796 Иначе
796   Если (ProjectionSpline.IsValid())
798     Вызывает ProjectionSpline->DestroyComponent()
799     Вызывает ProjectionSpline.Reset()
```

<a id="sym-257924"></a>

## UDrawSplineTool::AddSplinePoint

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 805 · function

```
void UDrawSplineTool::AddSplinePoint(const FVector3d & HitLocation,const FVector3d & HitNormal)
```

AST · строки 805–823

```
807 Объявляет — using namespace DrawSplineToolLocals;
808 Если (!WorkingSpline.IsValid())
810   Завершает вызов без значения
813 Объявляет — int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
814 Объявляет — FVector3d UpVectorToUse = GetUpVectorToUse(HitLocation, HitNormal, NumSplinePoints);
816 Вызывает WorkingSpline->AddSplinePoint(HitLocation, ESplineCoordinateSpace::World, /*bUpdate =*/ false)
818 Вызывает WorkingSpline->SetUpVectorAtSplinePoint(NumSplinePoints, UpVectorToUse, ESplineCoordinateSpace::World, /*bUpdate =*/ true)
821 Вызывает RefitToSurface()
```

<a id="sym-257925"></a>

## UDrawSplineTool::GetUpVectorToUse

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 825 · function

```
FVector3d UDrawSplineTool::GetUpVectorToUse(const FVector3d & HitLocation,const FVector3d & HitNormal,int32 NumSplinePointsBeforehand)
```

AST · строки 825–855

```
827 Объявляет — FVector3d UpVectorToUse = HitNormal;
828 Выбор ветви — switch (Settings->UpVectorMode)
830   Ветка EDrawSplineUpVectorMode::AlignToPrevious
832     Если (NumSplinePointsBeforehand == 0)
836     Иначе
836       Если (NumSplinePointsBeforehand > 1)
838         Записывает в UpVectorToUse значение WorkingSpline->GetUpVectorAtSplinePoint(NumSplinePointsBeforehand - 1, ESplineCoordinateSpace::World)
840       Иначе
845         Объявляет — FVector3d LocalUpVector = WorkingSpline->GetRotationAtSplinePoint(0, ESplineCoordinateSpace::Local).RotateVector(WorkingSpline->DefaultUpVector);
846         Записывает в UpVectorToUse значение WorkingSpline->GetComponentTransform().TransformVectorNoScale(LocalUpVector)
848     Выходит из ближайшего цикла или switch — break;
850   Ветка EDrawSplineUpVectorMode::UseHitNormal
851     Выходит из ближайшего цикла или switch — break;
854 Возвращает UpVectorToUse
```

<a id="sym-257926"></a>

## UDrawSplineTool::Raycast

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 857 · function

```
bool UDrawSplineTool::Raycast(const FRay & WorldRay,FVector3d & HitLocationOut,FVector3d & HitNormalOut,double & HitTOut)
```

AST · строки 857–925

```
859 Объявляет — double BestHitT = TNumericLimits<double>::Max();
861 Если (Settings->bHitCustomPlane)
863   Объявляет — FVector IntersectionPoint;
864   Объявляет — bool bHitPlane = false;
865   Вызывает GizmoMath::RayPlaneIntersectionPoint(PlaneMechanic->Plane.Origin, PlaneMechanic->Plane.Z(), WorldRay.Origin, WorldRay.Direction, bHitPlane, IntersectionPoint)
868   Если (bHitPlane)
870     Записывает в HitLocationOut значение IntersectionPoint
871     Записывает в HitNormalOut значение PlaneMechanic->Plane.Z()
872     Записывает в HitTOut значение WorldRay.GetParameter(IntersectionPoint)
873     Записывает в BestHitT значение HitTOut
877 Если (Settings->bHitWorld)
879   Объявляет — FHitResult GeometryHit;
880   Объявляет — TArray<const UPrimitiveComponent*> ComponentsToIgnore;
881   Если (PreviewActor)
883     Вызывает PreviewActor->GetComponents<const UPrimitiveComponent>(ComponentsToIgnore)
885   Если (ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, GeometryHit, WorldRay, &ComponentsToIgnore) && GeometryHit.Distance < BestHitT)
888     Записывает в HitLocationOut значение GeometryHit.ImpactPoint
889     Записывает в HitNormalOut значение GeometryHit.ImpactNormal
890     Записывает в HitTOut значение GeometryHit.Distance
891     Записывает в BestHitT значение HitTOut
896 Если (Settings->bHitGroundPlanes && BestHitT == TNumericLimits<double>::Max())
898   Объявляет — FVector3d PlaneNormal = CameraState.bIsOrthographic ? -WorldRay.Direction : FVector3d::UnitZ();
899   Объявляет — FVector IntersectionPoint;
900   Объявляет — bool bHitPlane = false;
901   Вызывает GizmoMath::RayPlaneIntersectionPoint(FVector3d::Zero(), PlaneNormal, WorldRay.Origin, WorldRay.Direction, bHitPlane, IntersectionPoint)
904   Если (bHitPlane)
906     Записывает в HitLocationOut значение IntersectionPoint
907     Записывает в HitNormalOut значение PlaneNormal
908     Записывает в HitTOut значение WorldRay.GetParameter(IntersectionPoint)
909     Записывает в BestHitT значение HitTOut
913 Если (Settings->ClickOffset != 0.0)
915   Объявляет — FVector3d OffsetDirection = HitNormalOut;
916   Если (Settings->OffsetMethod == ESplineOffsetMethod::Custom)
918     Записывает в OffsetDirection значение Settings->OffsetDirection.GetSafeNormal(UE_SMALL_NUMBER, FVector3d::UnitZ())
921   Обновляет HitLocationOut операцией += с OffsetDirection * Settings->ClickOffset
924 Возвращает BestHitT < TNumericLimits<double>::Max()
```

<a id="sym-257927"></a>

## UDrawSplineTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 927 · function

```
FInputRayHit UDrawSplineTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 927–936

```
929 Объявляет — FVector3d HitLocation, HitNormal;
930 Объявляет — double HitT;
931 Если (Raycast(ClickPos.WorldRay, HitLocation, HitNormal, HitT))
933   Возвращает FInputRayHit(HitT)
935 Возвращает FInputRayHit()
```

<a id="sym-257928"></a>

## UDrawSplineTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 938 · function

```
void UDrawSplineTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 938–982

```
940 Объявляет — using namespace DrawSplineToolLocals;
942 Объявляет — FVector3d HitLocation, HitNormal;
943 Объявляет — double HitT;
944 Если (Raycast(ClickPos.WorldRay, HitLocation, HitNormal, HitT))
946   Выбор ветви — switch (Settings->DrawMode)
948     Ветка EDrawSplineDrawMode::ClickAutoTangent
949     Ветка EDrawSplineDrawMode::FreeDraw
951       Вызывает AddSplinePoint(HitLocation, HitNormal)
953       Объявляет — int32 PointIndex = WorkingSpline->GetNumberOfSplinePoints() - 1;
954       Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FSimplePointInsertionChange>( HitLocation, WorkingSpline->GetUpVectorAtSplinePoint(PointIndex, ESplineCoordinateSpace::World)), AddPointTransactionName)
959       Выходит из ближайшего цикла или switch — break;
961     Ветка EDrawSplineDrawMode::TangentDrag
963       Вызывает AddSplinePoint(HitLocation, HitNormal)
965       Объявляет — int32 PointIndex = WorkingSpline->GetNumberOfSplinePoints() - 1;
966       Вызывает WorkingSpline->SetTangentAtSplinePoint(PointIndex, FVector3d::Zero(), ESplineCoordinateSpace::World, true)
970       Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FTangentPointInsertionChange>( HitLocation, WorkingSpline->GetUpVectorAtSplinePoint(PointIndex, ESplineCoordinateSpace::World), FVector3d::Zero()), AddPointTransactionName)
976       Выходит из ближайшего цикла или switch — break;
980   Записывает в bNeedToRerunConstructionScript значение true
```

<a id="sym-257929"></a>

## UDrawSplineTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 984 · function

```
FInputRayHit UDrawSplineTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 984–993

```
986 Объявляет — FVector3d HitLocation, HitNormal;
987 Объявляет — double HitT;
988 Если (Raycast(PressPos.WorldRay, HitLocation, HitNormal, HitT))
990   Возвращает FInputRayHit(HitT)
992 Возвращает FInputRayHit()
```

<a id="sym-257930"></a>

## UDrawSplineTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 995 · function

```
void UDrawSplineTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 995–1015

```
997 Объявляет — FVector3d HitLocation, HitNormal;
998 Объявляет — double HitT;
1000 Вызывает LongTransactions.Open(DrawSplineToolLocals::AddPointTransactionName, GetToolManager())
1003 Если (ensure(Raycast(PressPos.WorldRay, HitLocation, HitNormal, HitT)))
1005   Вызывает AddSplinePoint(HitLocation, HitNormal)
1007   Если (Settings->DrawMode == EDrawSplineDrawMode::FreeDraw)
1010     Записывает в FreeDrawStrokeStartIndex значение WorkingSpline->GetNumberOfSplinePoints() - 1
1013   Записывает в bNeedToRerunConstructionScript значение bNeedToRerunConstructionScript || Settings->bRerunConstructionScriptOnDrag
```

<a id="sym-257931"></a>

## UDrawSplineTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1017 · function

```
void UDrawSplineTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 1017–1082

```
1019 Объявляет — using namespace DrawSplineToolLocals;
1021 Объявляет — int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
1022 Если (!ensure(NumSplinePoints > 0))
1024   Завершает вызов без значения
1027 Объявляет — FVector3d HitLocation, HitNormal;
1028 Объявляет — double HitT;
1029 Если (Raycast(DragPos.WorldRay, HitLocation, HitNormal, HitT))
1031   Выбор ветви — switch (Settings->DrawMode)
1033     Ветка EDrawSplineDrawMode::ClickAutoTangent
1036       Объявляет — FVector3d UpVector = GetUpVectorToUse(HitLocation, HitNormal, NumSplinePoints);
1037       Вызывает WorkingSpline->SetLocationAtSplinePoint(NumSplinePoints - 1, HitLocation, ESplineCoordinateSpace::World, false)
1038       Вызывает WorkingSpline->SetUpVectorAtSplinePoint(NumSplinePoints - 1, UpVector, ESplineCoordinateSpace::World, true)
1040       Выходит из ближайшего цикла или switch — break;
1042     Ветка EDrawSplineDrawMode::TangentDrag
1045       Объявляет — FVector3d LastPoint = WorkingSpline->GetLocationAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World);
1046       Объявляет — FVector3d Tangent = (HitLocation - LastPoint) / GetNonzeroTangentScale();
1047       Вызывает WorkingSpline->SetTangentAtSplinePoint(NumSplinePoints - 1, Tangent, ESplineCoordinateSpace::World, true)
1048       Записывает в bDrawTangentForLastPoint значение true
1049       Выходит из ближайшего цикла или switch — break;
1052     Ветка EDrawSplineDrawMode::FreeDraw
1056       Если (!bFreeDrawPlacedPreviewPoint)
1058         Вызывает AddSplinePoint(HitLocation, HitNormal)
1059         Записывает в bFreeDrawPlacedPreviewPoint значение true
1061       Иначе
1063         Объявляет — FVector3d PreviousPoint = WorkingSpline->GetLocationAtSplinePoint(NumSplinePoints - 2, ESplineCoordinateSpace::World);
1064         Если (FVector3d::DistSquared(HitLocation, PreviousPoint) >= Settings->MinPointSpacing * Settings->MinPointSpacing)
1066           Вызывает AddSplinePoint(HitLocation, HitNormal)
1068         Иначе
1071           Объявляет — FVector3d UpVector = GetUpVectorToUse(HitLocation, HitNormal, NumSplinePoints);
1072           Вызывает WorkingSpline->SetLocationAtSplinePoint(NumSplinePoints - 1, HitLocation, ESplineCoordinateSpace::World, false)
1073           Вызывает WorkingSpline->SetUpVectorAtSplinePoint(NumSplinePoints - 1, UpVector, ESplineCoordinateSpace::World, true)
1076       Выходит из ближайшего цикла или switch — break;
1081 Записывает в bNeedToRerunConstructionScript значение bNeedToRerunConstructionScript || Settings->bRerunConstructionScriptOnDrag
```

<a id="sym-257932"></a>

## UDrawSplineTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1084 · function

```
void UDrawSplineTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 1084–1088

```
1086 Вызывает OnClickDrag(ReleasePos)
1087 Вызывает OnTerminateDragSequence()
```

<a id="sym-257933"></a>

## UDrawSplineTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1089 · function

```
void UDrawSplineTool::OnTerminateDragSequence()
```

AST · строки 1089–1140

```
1091 Объявляет — using namespace DrawSplineToolLocals;
1093 Записывает в bDrawTangentForLastPoint значение false
1094 Записывает в bFreeDrawPlacedPreviewPoint значение false
1095 Записывает в bNeedToRerunConstructionScript значение true
1097 Объявляет — int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
1100 Выбор ветви — switch (Settings->DrawMode)
1102   Ветка EDrawSplineDrawMode::ClickAutoTangent
1104     Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FSimplePointInsertionChange>( WorkingSpline->GetLocationAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World), WorkingSpline->GetUpVectorAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World)), AddPointTransactionName)
1109     Выходит из ближайшего цикла или switch — break;
1111   Ветка EDrawSplineDrawMode::TangentDrag
1113     Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FTangentPointInsertionChange>( WorkingSpline->GetLocationAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World), WorkingSpline->GetUpVectorAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World), WorkingSpline->GetTangentAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World)), AddPointTransactionName)
1119     Выходит из ближайшего цикла или switch — break;
1122   Ветка EDrawSplineDrawMode::FreeDraw
1124     Объявляет — TArray<FVector3d> HitLocations;
1125     Объявляет — TArray<FVector3d> UpVectors;
1126     Цикл — for (int32 i = FreeDrawStrokeStartIndex; i < NumSplinePoints; ++i)
1128       Вызывает HitLocations.Add(WorkingSpline->GetLocationAtSplinePoint(i, ESplineCoordinateSpace::World))
1129       Вызывает UpVectors.Add(WorkingSpline->GetUpVectorAtSplinePoint(i, ESplineCoordinateSpace::World))
1132     Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FStrokeInsertionChange>(HitLocations, UpVectors), AddPointTransactionName)
1135     Выходит из ближайшего цикла или switch — break;
1139 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-257934"></a>

## UDrawSplineTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1143 · function

```
void UDrawSplineTool::OnTick(float DeltaTime)
```

AST · строки 1143–1190

```
1145 Если (PlaneMechanic)
1147   Вызывает PlaneMechanic->Tick(DeltaTime)
1151 Если (PreviewActor && !WorkingSpline.IsValid())
1153   Записывает в bNeedToRerunConstructionScript значение true
1156 Если (bNeedToRerunConstructionScript)
1158   Записывает в bNeedToRerunConstructionScript значение false
1159   Если (PreviewActor)
1161     Вызывает PreviewActor->RerunConstructionScripts()
1166     Если (!WorkingSpline.IsValid())
1168       Объявляет — TInlineComponentArray<USplineComponent*> SplineComponents;
1169       Вызывает PreviewActor->GetComponents<USplineComponent>(SplineComponents)
1171       Если (ensure(SplineRecaptureIndex >= 0 && SplineRecaptureIndex < SplineComponents.Num()))
1173         Записывает в WorkingSpline значение SplineComponents[SplineRecaptureIndex]
1175       Иначе
1179         Записывает в Settings->OutputMode значение EDrawSplineOutputMode::EmptyActor
1180         Вызывает Settings->CheckAndUpdateWatched()
1186 Если (!WorkingSpline.IsValid())
1188   Вызывает GetToolManager()->PostActiveToolShutdownRequest(this, EToolShutdownType::Cancel, true, LOCTEXT("LostWorkingSpline", "The Draw Spline tool must close because the in-progress spline has been unexpectedly deleted."))
```

<a id="sym-257935"></a>

## UDrawSplineTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1192 · function

```
void UDrawSplineTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1192–1225

```
1194 Объявляет — using namespace DrawSplineToolLocals;
1196 Вызывает Super::Render(RenderAPI)
1198 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
1200 Если (PlaneMechanic)
1202   Вызывает PlaneMechanic->Render(RenderAPI)
1205 Если (!Settings->bFitToSurface && WorkingSpline.IsValid())
1207   Если (bDrawTangentForLastPoint)
1209     Вызывает DrawTangent(*WorkingSpline, WorkingSpline->GetNumberOfSplinePoints() - 1, *RenderAPI)
1212   Объявляет — SplineUtil::FDrawSplineSettings DrawSettings;
1213   Записывает в DrawSettings.ScaleVisualizationWidth значение Settings->FrameVisualizationWidth
1214   Вызывает SplineUtil::DrawSpline(*WorkingSpline, *RenderAPI, DrawSettings)
1217 Если (Settings->bFitToSurface && ProjectionSpline.IsValid())
1219   Объявляет — SplineUtil::FDrawSplineSettings DrawSettings;
1220   Записывает в DrawSettings.ScaleVisualizationWidth значение Settings->FrameVisualizationWidth
1221   Записывает в DrawSettings.RegularColor значение FColor::Cyan
1222   Вызывает SplineUtil::DrawSpline(*ProjectionSpline, *RenderAPI, DrawSettings)
```

<a id="sym-257936"></a>

## UDrawSplineTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1227 · function

```
void UDrawSplineTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 1227–1229

```
1228 Пустое тело функции.
```

<a id="sym-257937"></a>

## UDrawSplineTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1231 · function

```
bool UDrawSplineTool::CanAccept() const
```

AST · строки 1231–1234

```
1233 Возвращает WorkingSpline.IsValid() && WorkingSpline->GetNumberOfSplinePoints() > 0
```

<a id="sym-257938"></a>

## UDrawSplineTool::SetSelectedActor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1237 · function

```
void UDrawSplineTool::SetSelectedActor(AActor * Actor)
```

Выполняет присваивание StartupSelectedActor из Actor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1237–1240

```
1239 Записывает в StartupSelectedActor значение Actor
```

<a id="sym-257939"></a>

## UDrawSplineTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1241 · function

```
void UDrawSplineTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1241–1244

```
1243 Записывает в TargetWorld значение World
```

<a id="sym-257940"></a>

## UDrawSplineToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1248 · function

```
bool UDrawSplineToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1248–1251

```
1250 Возвращает true
```

<a id="sym-257941"></a>

## UDrawSplineToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1253 · function

```
USingleSelectionMeshEditingTool * UDrawSplineToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 1253–1256

```
1255 Возвращает NewObject<UDrawSplineTool>(SceneState.ToolManager)
```

<a id="sym-257942"></a>

## UDrawSplineToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1258 · function

```
void UDrawSplineToolBuilder::InitializeNewTool(USingleSelectionMeshEditingTool * Tool,const FToolBuilderState & SceneState) const
```

AST · строки 1258–1271

```
1261 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
1262 Вызывает Tool->SetTarget(Target)
1263 Вызывает Tool->SetWorld(SceneState.World)
1266 Если (UDrawSplineTool* const SplineTool = Cast<UDrawSplineTool>(Tool))
1269   Вызывает SplineTool->SetSelectedActor(ToolBuilderUtil::FindFirstActor(SceneState, [](AActor*) { return true; }))
```

<a id="sym-257943"></a>

## UDrawSplineToolBuilder::InitializeNewTool::__anonbcef97590f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1269 · function

```
UDrawSplineToolBuilder::InitializeNewTool::__anonbcef97590f02(AActor*)
```

Лямбда AST · строки 1269–1269

```
1269 Захват лямбды — []
1269 Возвращает true
```

<a id="sym-257944"></a>

## UDrawSplineTool::FSplineChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1273 · function

```
void UDrawSplineTool::FSplineChange::Apply(UObject * Object)
```

Границы Ctags · строки 1273–1289

```
1275 Объявляет — UDrawSplineTool* Tool = Cast<UDrawSplineTool>(Object);
1276 Если (!ensure(Tool))
1278   Завершает вызов без значения
1280 Объявляет — TWeakObjectPtr<USplineComponent> Spline = Tool->WorkingSpline;
1281 Если (!ensure(Spline.IsValid()))
1283   Завершает вызов без значения
1286 Вызывает Apply(*Spline)
1288 Записывает в Tool->bNeedToRerunConstructionScript значение true
```

<a id="sym-257945"></a>

## UDrawSplineTool::FSplineChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/DrawSplineTool.cpp, строка 1291 · function

```
void UDrawSplineTool::FSplineChange::Revert(UObject * Object)
```

Границы Ctags · строки 1291–1307

```
1293 Объявляет — UDrawSplineTool* Tool = Cast<UDrawSplineTool>(Object);
1294 Если (!ensure(Tool))
1296   Завершает вызов без значения
1298 Объявляет — TWeakObjectPtr<USplineComponent> Spline = Tool->WorkingSpline;
1299 Если (!ensure(Spline.IsValid()))
1301   Завершает вызов без значения
1304 Вызывает Revert(*Spline)
1306 Записывает в Tool->bNeedToRerunConstructionScript значение true
```

<a id="sym-257946"></a>

## UEditMeshMaterialsEditActions::PostMaterialAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 26 · function

```
void UEditMeshMaterialsEditActions::PostMaterialAction(EEditMeshMaterialsToolActions Action)
```

AST · строки 26–32

```
28 Если (ParentTool.IsValid() && Cast<UEditMeshMaterialsTool>(ParentTool))
30   Вызывает Cast<UEditMeshMaterialsTool>(ParentTool)->RequestMaterialAction(Action)
```

<a id="sym-257947"></a>

## UEditMeshMaterialsToolProperties::UpdateFromMaterialsList

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 36 · function

```
void UEditMeshMaterialsToolProperties::UpdateFromMaterialsList()
```

AST · строки 36–57

```
38 Объявляет — const int32 ActiveMaterialIdx = GetSelectedMaterialIndex();
40 Вызывает MaterialNamesList.Reset()
41 Цикл — for ( int32 k = 0; k < Materials.Num(); ++k)
43   Объявляет — UMaterialInterface* Mat = Materials[k];
44   Объявляет — FString MatName = (Mat != nullptr) ? Mat->GetName() : "(none)";
45   Объявляет — FString UseName = FString::Printf(TEXT("[%d] %s"), k, *MatName);
46   Вызывает MaterialNamesList.Add(UseName)
49 Если (MaterialNamesList.Num() == 0)
51   Записывает в ActiveMaterial значение TEXT("(no materials)")
52   Завершает вызов без значения
56 Записывает в ActiveMaterial значение MaterialNamesList[ActiveMaterialIdx < MaterialNamesList.Num() ? ActiveMaterialIdx : 0]
```

<a id="sym-257948"></a>

## UEditMeshMaterialsToolProperties::GetSelectedMaterialIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 59 · function

```
int32 UEditMeshMaterialsToolProperties::GetSelectedMaterialIndex() const
```

AST · строки 59–69

```
61 Цикл — for (int32 k = 0; k < MaterialNamesList.Num(); ++k)
63   Если (MaterialNamesList[k] == ActiveMaterial)
65     Возвращает k
68 Возвращает 0
```

<a id="sym-257949"></a>

## UEditMeshMaterialsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 77 · function

```
UMeshSurfacePointTool * UEditMeshMaterialsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 77–82

```
79 Объявляет — UEditMeshMaterialsTool* SelectionTool = NewObject<UEditMeshMaterialsTool>(SceneState.ToolManager);
80 Вызывает SelectionTool->SetWorld(SceneState.World)
81 Возвращает SelectionTool
```

<a id="sym-257950"></a>

## UEditMeshMaterialsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 84 · function

```
bool UEditMeshMaterialsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 84–89

```
86 Возвращает UMeshSelectionToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-257951"></a>

## UEditMeshMaterialsToolBuilder::CanBuildTool::__anon6e6baaf50102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 88 · function

```
UEditMeshMaterialsToolBuilder::CanBuildTool::__anon6e6baaf50102(UActorComponent& Component)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-257952"></a>

## UEditMeshMaterialsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 92 · function

```
void UEditMeshMaterialsTool::Setup()
```

AST · строки 92–123

```
94 Вызывает UMeshSelectionTool::Setup()
96 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Edit Materials"))
98 Вызывает PreviewMesh->ClearOverrideRenderMaterial()
100 Объявляет — FComponentMaterialSet AssetMaterials = UE::ToolTarget::GetMaterialSet(Target, true);
101 Записывает в MaterialProps->Materials значение AssetMaterials.Materials
102 Записывает в CurrentMaterials значение MaterialProps->Materials
103 Записывает в InitialMaterialKey значение GetMaterialKey()
105 Записывает в MaterialSetWatchIndex значение MaterialProps->WatchProperty<FMaterialSetKey>( [this](){ return GetMaterialKey(); }, [this](FMaterialSetKey NewKey) { OnMaterialSetChanged(); })
109 Объявляет — FComponentMaterialSet ComponentMaterials = UE::ToolTarget::GetMaterialSet(Target, false);
110 Если (ComponentMaterials != AssetMaterials)
112   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("MaterialWarning", "The selected Component has a different Material set than the underlying Asset. Asset materials are shown."), EToolMessageLevel::UserWarning)
118 Вызывает PreviewMesh->GetOnMeshChanged().AddLambda([this]() { UpdateMaterialSetErrors(); })
```

<a id="sym-257953"></a>

## UEditMeshMaterialsTool::Setup::__anon6e6baaf50202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 106 · function

```
UEditMeshMaterialsTool::Setup::__anon6e6baaf50202()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает GetMaterialKey()
```

<a id="sym-257954"></a>

## UEditMeshMaterialsTool::Setup::__anon6e6baaf50302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 107 · function

```
UEditMeshMaterialsTool::Setup::__anon6e6baaf50302(FMaterialSetKey NewKey)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Вызывает OnMaterialSetChanged()
```

<a id="sym-257955"></a>

## UEditMeshMaterialsTool::Setup::__anon6e6baaf50402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 119 · function

```
UEditMeshMaterialsTool::Setup::__anon6e6baaf50402()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Вызывает UpdateMaterialSetErrors()
```

<a id="sym-257956"></a>

## UEditMeshMaterialsTool::FindMaxActiveMaterialID

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 126 · function

```
int32 UEditMeshMaterialsTool::FindMaxActiveMaterialID() const
```

AST · строки 126–142

```
128 Объявляет — int32 MaxActiveMaterialID = -1;
129 Вызывает PreviewMesh->ProcessMesh([&MaxActiveMaterialID](const FDynamicMesh3& Mesh) { if (!Mesh.HasAttributes()) { return; } const FDynamicMeshMaterialAttribute* MaterialAttrib = Mesh.Attributes()->GetMaterialID(); for (int32 TID : Mesh.TriangleIndicesItr()) { MaxActiveMaterialID = FMath::Max(MaxActiveMaterialID, MaterialAttrib->GetValue(TID)); } })
141 Возвращает MaxActiveMaterialID
```

<a id="sym-257957"></a>

## UEditMeshMaterialsTool::FindMaxActiveMaterialID::__anon6e6baaf50502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 130 · function

```
UEditMeshMaterialsTool::FindMaxActiveMaterialID::__anon6e6baaf50502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 130–140

```
129 Захват лямбды — [&MaxActiveMaterialID]
131 Если (!Mesh.HasAttributes())
133   Завершает вызов без значения
135 Объявляет — const FDynamicMeshMaterialAttribute* MaterialAttrib = Mesh.Attributes()->GetMaterialID();
136 Перебор — for (int32 TID : Mesh.TriangleIndicesItr())
138   Записывает в MaxActiveMaterialID значение FMath::Max(MaxActiveMaterialID, MaterialAttrib->GetValue(TID))
```

<a id="sym-257958"></a>

## UEditMeshMaterialsTool::FixInvalidMaterialIDs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 145 · function

```
bool UEditMeshMaterialsTool::FixInvalidMaterialIDs()
```

AST · строки 145–170

```
147 Объявляет — int32 NumMaterials = MaterialProps->Materials.Num();
148 Если (!ensure(NumMaterials > 0))
150   Возвращает false
152 Объявляет — bool bHasChanged = false;
153 Вызывает PreviewMesh->EditMesh([NumMaterials, &bHasChanged](FDynamicMesh3& Mesh) { if (!Mesh.HasAttributes()) { return; } FDynamicMeshMaterialAttribute* MaterialAttrib = Mesh.Attributes()->GetMaterialID(); for (int32 TID : Mesh.TriangleIndicesItr()) { if (MaterialAttrib->GetValue(TID) >= NumMaterials) { MaterialAttrib->SetValue(TID, NumMaterials - 1); bHasChanged = true; } } })
169 Возвращает bHasChanged
```

<a id="sym-257959"></a>

## UEditMeshMaterialsTool::FixInvalidMaterialIDs::__anon6e6baaf50602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 154 · function

```
UEditMeshMaterialsTool::FixInvalidMaterialIDs::__anon6e6baaf50602(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 154–168

```
153 Захват лямбды — [NumMaterials, &bHasChanged]
155 Если (!Mesh.HasAttributes())
157   Завершает вызов без значения
159 Объявляет — FDynamicMeshMaterialAttribute* MaterialAttrib = Mesh.Attributes()->GetMaterialID();
160 Перебор — for (int32 TID : Mesh.TriangleIndicesItr())
162   Если (MaterialAttrib->GetValue(TID) >= NumMaterials)
164     Вызывает MaterialAttrib->SetValue(TID, NumMaterials - 1)
165     Записывает в bHasChanged значение true
```

<a id="sym-257960"></a>

## UEditMeshMaterialsTool::CreateEditActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 172 · function

```
UMeshSelectionToolActionPropertySet * UEditMeshMaterialsTool::CreateEditActions()
```

AST · строки 172–177

```
174 Объявляет — UEditMeshMaterialsEditActions* Actions = NewObject<UEditMeshMaterialsEditActions>(this);
175 Вызывает Actions->Initialize(this)
176 Возвращает Actions
```

<a id="sym-257961"></a>

## UEditMeshMaterialsTool::AddSubclassPropertySets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 179 · function

```
void UEditMeshMaterialsTool::AddSubclassPropertySets()
```

AST · строки 179–184

```
181 Записывает в MaterialProps значение NewObject<UEditMeshMaterialsToolProperties>(this)
182 Вызывает MaterialProps->RestoreProperties(this)
183 Вызывает AddToolPropertySource(MaterialProps)
```

<a id="sym-257962"></a>

## UEditMeshMaterialsTool::RequestMaterialAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 187 · function

```
void UEditMeshMaterialsTool::RequestMaterialAction(EEditMeshMaterialsToolActions ActionType)
```

AST · строки 187–196

```
189 Если (bHavePendingAction)
191   Завершает вызов без значения
194 Записывает в PendingSubAction значение ActionType
195 Записывает в bHavePendingSubAction значение true
```

<a id="sym-257963"></a>

## UEditMeshMaterialsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 201 · function

```
void UEditMeshMaterialsTool::OnTick(float DeltaTime)
```

AST · строки 201–211

```
203 Вызывает UMeshSelectionTool::OnTick(DeltaTime)
205 Если (bHavePendingSubAction)
207   Вызывает ApplyMaterialAction(PendingSubAction)
208   Записывает в bHavePendingSubAction значение false
209   Записывает в PendingSubAction значение EEditMeshMaterialsToolActions::NoAction
```

<a id="sym-257964"></a>

## UEditMeshMaterialsTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 214 · function

```
void UEditMeshMaterialsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 214–290

```
216 Вызывает UDynamicMeshBrushTool::RegisterActions(ActionSet)
224 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 50, TEXT("TriSelectIncreaseSize"), LOCTEXT("TriSelectIncreaseSize", "Increase Size"), LOCTEXT("TriSelectIncreaseSizeTooltip", "Increase Brush Size"), EModifierKey::None, EKeys::D, [this]() { IncreaseBrushSizeAction(); })
231 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 51, TEXT("TriSelectDecreaseSize"), LOCTEXT("TriSelectDecreaseSize", "Decrease Size"), LOCTEXT("TriSelectDecreaseSizeTooltip", "Decrease Brush Size"), EModifierKey::None, EKeys::S, [this]() { DecreaseBrushSizeAction(); })
238 Ветка препроцессора — #if WITH_EDITOR // enum HasMetaData() is not available at runtime
239   Вызывает ActionSet.RegisterAction(this, (int32)EMeshSelectionToolActions::CycleSelectionMode, TEXT("CycleSelectionMode"), LOCTEXT("CycleSelectionMode", "Cycle Selection Mode"), LOCTEXT("CycleSelectionModeTooltip", "Cycle through selection modes"), EModifierKey::None, EKeys::Q, [this]() { const UEnum* SelectionModeEnum = StaticEnum<EMeshSelectionToolPrimaryMode>(); check(SelectionModeEnum); int32 NumEnum = SelectionModeEnum->NumEnums() - 1; do { SelectionProps->SelectionMode = (EMeshSelectionToolPrimaryMode)(((int32)SelectionProps->SelectionMode + 1) % NumEnum); } while (SelectionModeEnum->HasMetaData(TEXT("Hidden"), (int32)SelectionProps->SelectionMode)); } )
254   Вызывает ActionSet.RegisterAction(this, (int32)EMeshSelectionToolActions::CycleViewMode, TEXT("CycleViewMode"), LOCTEXT("CycleViewMode", "Cycle View Mode"), LOCTEXT("CycleViewModeTooltip", "Cycle through face coloring modes"), EModifierKey::None, EKeys::A, [this]() { const UEnum* ViewModeEnum = StaticEnum<EMeshFacesColorMode>(); check(ViewModeEnum); int32 NumEnum = ViewModeEnum->NumEnums() - 1; do { SelectionProps->FaceColorMode = (EMeshFacesColorMode)(((int32)SelectionProps->FaceColorMode + 1) % NumEnum); } while (ViewModeEnum->HasMetaData(TEXT("Hidden"), (int32)SelectionProps->FaceColorMode)); } )
270 Вызывает ActionSet.RegisterAction(this, (int32)EMeshSelectionToolActions::ShrinkSelection, TEXT("ShrinkSelection"), LOCTEXT("ShrinkSelection", "Shrink Selection"), LOCTEXT("ShrinkSelectionTooltip", "Shrink selection"), EModifierKey::Shift, EKeys::Comma, [this]() { GrowShrinkSelection(false); })
277 Вызывает ActionSet.RegisterAction(this, (int32)EMeshSelectionToolActions::GrowSelection, TEXT("GrowSelection"), LOCTEXT("GrowSelection", "Grow Selection"), LOCTEXT("GrowSelectionTooltip", "Grow selection"), EModifierKey::Shift, EKeys::Period, [this]() { GrowShrinkSelection(true); })
284 Вызывает ActionSet.RegisterAction(this, (int32)EMeshSelectionToolActions::OptimizeSelection, TEXT("OptimizeSelection"), LOCTEXT("OptimizeSelection", "Optimize Selection"), LOCTEXT("OptimizeSelectionTooltip", "Optimize selection"), EModifierKey::None, EKeys::O, [this]() { OptimizeSelection(); })
```

<a id="sym-257965"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 229 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50702()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [this]
229 Вызывает IncreaseBrushSizeAction()
```

<a id="sym-257966"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 236 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50802()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Вызывает DecreaseBrushSizeAction()
```

<a id="sym-257967"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 244 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50902()
```

Лямбда AST · строки 244–251

```
244 Захват лямбды — [this]
245 Объявляет — const UEnum* SelectionModeEnum = StaticEnum<EMeshSelectionToolPrimaryMode>();
246 Вызывает check(SelectionModeEnum)
247 Объявляет — int32 NumEnum = SelectionModeEnum->NumEnums() - 1;
248 Тело цикла — do
249   Записывает в SelectionProps->SelectionMode значение (EMeshSelectionToolPrimaryMode)(((int32)SelectionProps->SelectionMode + 1) % NumEnum)
248 Условие продолжения — (SelectionModeEnum->HasMetaData(TEXT("Hidden"), (int32)SelectionProps->SelectionMode))
```

<a id="sym-257968"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 259 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50a02()
```

Лямбда AST · строки 259–266

```
259 Захват лямбды — [this]
260 Объявляет — const UEnum* ViewModeEnum = StaticEnum<EMeshFacesColorMode>();
261 Вызывает check(ViewModeEnum)
262 Объявляет — int32 NumEnum = ViewModeEnum->NumEnums() - 1;
263 Тело цикла — do
264   Записывает в SelectionProps->FaceColorMode значение (EMeshFacesColorMode)(((int32)SelectionProps->FaceColorMode + 1) % NumEnum)
263 Условие продолжения — (ViewModeEnum->HasMetaData(TEXT("Hidden"), (int32)SelectionProps->FaceColorMode))
```

<a id="sym-257969"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 275 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50b02()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [this]
275 Вызывает GrowShrinkSelection(false)
```

<a id="sym-257970"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 282 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50c02()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Вызывает GrowShrinkSelection(true)
```

<a id="sym-257971"></a>

## UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 289 · function

```
UEditMeshMaterialsTool::RegisterActions::__anon6e6baaf50d02()
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [this]
289 Вызывает OptimizeSelection()
```

<a id="sym-257972"></a>

## UEditMeshMaterialsTool::ApplyMaterialAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 293 · function

```
void UEditMeshMaterialsTool::ApplyMaterialAction(EEditMeshMaterialsToolActions ActionType)
```

AST · строки 293–301

```
295 Выбор ветви — switch (ActionType)
297   Ветка EEditMeshMaterialsToolActions::AssignMaterial
298     Вызывает AssignMaterialToSelectedTriangles()
299     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-257973"></a>

## UEditMeshMaterialsTool::AssignMaterialToSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 304 · function

```
void UEditMeshMaterialsTool::AssignMaterialToSelectedTriangles()
```

AST · строки 304–352

```
306 Вызывает check(SelectionType == EMeshSelectionElementType::Face)
307 Объявляет — TArray<int32> SelectedFaces = Selection->GetElements(EMeshSelectionElementType::Face);
308 Если (SelectedFaces.Num() == 0)
310   Завершает вызов без значения
313 Объявляет — TUniquePtr<FToolCommandChangeSequence> ChangeSeq = MakeUnique<FToolCommandChangeSequence>();
316 Вызывает BeginChange(false)
317 Перебор — for (int tid : SelectedFaces)
319   Вызывает ActiveSelectionChange->Add(tid)
321 Вызывает Selection->RemoveIndices(EMeshSelectionElementType::Face, SelectedFaces)
322 Объявляет — TUniquePtr<FToolCommandChange> SelectionChange = EndChange();
323 Вызывает ChangeSeq->AppendChange(Selection, MoveTemp(SelectionChange))
325 Объявляет — int32 SetMaterialID = MaterialProps->GetSelectedMaterialIndex();
329 Объявляет — TUniquePtr<FMeshChange> MeshChange = PreviewMesh->TrackedEditMesh( [&SelectedFaces, SetMaterialID](FDynamicMesh3& Mesh, FDynamicMeshChangeTracker& ChangeTracker) { if (Mesh.Attributes() && Mesh.Attributes()->HasMaterialID()) { FDynamicMeshMaterialAttribute* MaterialIDAttrib = Mesh.Attributes()->GetMaterialID(); for (int tid : SelectedFaces) { ChangeTracker.SaveTriangle(tid, true); MaterialIDAttrib->SetNewValue(tid, SetMaterialID); } } });
342 Вызывает ChangeSeq->AppendChange(PreviewMesh, MoveTemp(MeshChange))
345 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(ChangeSeq), LOCTEXT("MeshSelectionToolAssignMaterial", "Assign Material"))
347 Записывает в bFullMeshInvalidationPending значение true
348 Вызывает OnExternalSelectionChange()
349 Записывает в bHaveModifiedMesh значение true
351 Вызывает UpdateMaterialSetErrors()
```

<a id="sym-257974"></a>

## UEditMeshMaterialsTool::AssignMaterialToSelectedTriangles::__anon6e6baaf50e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 331 · function

```
UEditMeshMaterialsTool::AssignMaterialToSelectedTriangles::__anon6e6baaf50e02(FDynamicMesh3& Mesh, FDynamicMeshChangeTracker& ChangeTracker)
```

Лямбда AST · строки 331–341

```
330 Захват лямбды — [&SelectedFaces, SetMaterialID]
332 Если (Mesh.Attributes() && Mesh.Attributes()->HasMaterialID())
334   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDAttrib = Mesh.Attributes()->GetMaterialID();
335   Перебор — for (int tid : SelectedFaces)
337     Вызывает ChangeTracker.SaveTriangle(tid, true)
338     Вызывает MaterialIDAttrib->SetNewValue(tid, SetMaterialID)
```

<a id="sym-257975"></a>

## UEditMeshMaterialsTool::OnMaterialSetChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 357 · function

```
void UEditMeshMaterialsTool::OnMaterialSetChanged()
```

AST · строки 357–374

```
359 Объявляет — TUniquePtr<FEditMeshMaterials_MaterialSetChange> MaterialChange = MakeUnique<FEditMeshMaterials_MaterialSetChange>();
360 Записывает в MaterialChange->MaterialsBefore значение CurrentMaterials
361 Записывает в MaterialChange->MaterialsAfter значение MaterialProps->Materials
363 Вызывает PreviewMesh->SetMaterials(MaterialProps->Materials)
365 Записывает в CurrentMaterials значение MaterialProps->Materials
367 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(MaterialChange), LOCTEXT("MaterialSetChange", "Material Change"))
369 Вызывает MaterialProps->UpdateFromMaterialsList()
371 Записывает в bHaveModifiedMaterials значение true
373 Вызывает UpdateMaterialSetErrors()
```

<a id="sym-257976"></a>

## UEditMeshMaterialsTool::UpdateMaterialSetErrors

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 377 · function

```
void UEditMeshMaterialsTool::UpdateMaterialSetErrors()
```

AST · строки 377–402

```
379 Объявляет — int32 NumMaterials = MaterialProps->Materials.Num();
380 Если (NumMaterials == 0)
382   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("NoMaterialsMessage", "Material Set must contain at least one Material"), EToolMessageLevel::UserWarning)
383   Записывает в bShowingMaterialSetError значение true
384   Записывает в bShowingNotEnoughMaterialsError значение false
386 Иначе
388   Объявляет — int32 MaxActiveMaterialID = FindMaxActiveMaterialID();
389   Если (MaxActiveMaterialID >= NumMaterials)
391     Вызывает GetToolManager()->DisplayMessage(FText::Format(LOCTEXT("NotEnoughMaterialsMessage", "Material Set only has {0} {0}|plural(one=material,other=materials), but mesh expects at least {1}. Will remap invalid material IDs on 'Accept'"), NumMaterials, MaxActiveMaterialID + 1), EToolMessageLevel::UserWarning)
392     Записывает в bShowingNotEnoughMaterialsError значение true
393     Записывает в bShowingMaterialSetError значение false
395   Иначе
395     Если (bShowingNotEnoughMaterialsError || bShowingMaterialSetError)
397       Вызывает GetToolManager()->DisplayMessage({}, EToolMessageLevel::UserWarning)
398       Записывает в bShowingNotEnoughMaterialsError значение false
399       Записывает в bShowingMaterialSetError значение false
```

<a id="sym-257977"></a>

## UEditMeshMaterialsTool::ExternalUpdateMaterialSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 406 · function

```
void UEditMeshMaterialsTool::ExternalUpdateMaterialSet(const TArray<UMaterialInterface * > & NewMaterialSet)
```

AST · строки 406–420

```
409 Вызывает SetToolPropertySourceEnabled(MaterialProps, false)
410 Записывает в MaterialProps->Materials значение NewMaterialSet
411 Вызывает SetToolPropertySourceEnabled(MaterialProps, true)
412 Вызывает PreviewMesh->SetMaterials(MaterialProps->Materials)
413 Записывает в CurrentMaterials значение MaterialProps->Materials
415 Вызывает UpdateMaterialSetErrors()
416 Если (ensure(MaterialSetWatchIndex > -1))
418   Вызывает MaterialProps->SilentUpdateWatcherAtIndex(MaterialSetWatchIndex)
```

<a id="sym-257978"></a>

## UEditMeshMaterialsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 424 · function

```
bool UEditMeshMaterialsTool::CanAccept() const
```

AST · строки 424–428

```
426 Возвращает (CurrentMaterials.Num() > 0) && (UMeshSelectionTool::CanAccept() || bHaveModifiedMaterials)
```

<a id="sym-257979"></a>

## UEditMeshMaterialsTool::ApplyShutdownAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 431 · function

```
void UEditMeshMaterialsTool::ApplyShutdownAction(EToolShutdownType ShutdownType)
```

AST · строки 431–461

```
433 Если (ShutdownType == EToolShutdownType::Accept)
435   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("EditMeshMaterialsTransactionName", "Edit Materials"))
437   Если (GetMaterialKey() != InitialMaterialKey)
439     Объявляет — FComponentMaterialSet NewMaterialSet;
440     Записывает в NewMaterialSet.Materials значение CurrentMaterials
441     Вызывает UE::ToolTarget::CommitMaterialSetUpdate(Target, NewMaterialSet, true)
444   Если (bShowingNotEnoughMaterialsError)
446     Объявляет — bool bFixedMaterialIDs = FixInvalidMaterialIDs();
447     Записывает в bHaveModifiedMesh значение bHaveModifiedMesh || bFixedMaterialIDs
450   Если (bHaveModifiedMesh)
452     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *PreviewMesh->GetMesh(), true)
455   Вызывает GetToolManager()->EndUndoTransaction()
457 Иначе
459   Вызывает UMeshSelectionTool::ApplyShutdownAction(ShutdownType)
```

<a id="sym-257980"></a>

## UEditMeshMaterialsTool::FMaterialSetKey::operator !=

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 466 · function

```
bool UEditMeshMaterialsTool::FMaterialSetKey::operator !=(const FMaterialSetKey & Key2) const
```

Границы Ctags · строки 466–481

```
468 Объявляет — int Num = Values.Num();
469 Если (Key2.Values.Num() != Num)
471   Возвращает true
473 Цикл — for (int j = 0; j < Num; ++j)
475   Если (Key2.Values[j] != Values[j])
477     Возвращает true
480 Возвращает false
```

<a id="sym-257981"></a>

## UEditMeshMaterialsTool::GetMaterialKey

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 483 · function

```
UEditMeshMaterialsTool::FMaterialSetKey UEditMeshMaterialsTool::GetMaterialKey()
```

AST · строки 483–491

```
485 Объявляет — FMaterialSetKey Key;
486 Перебор — for (UMaterialInterface* Material : MaterialProps->Materials)
488   Вызывает Key.Values.Add(Material)
490 Возвращает Key
```

<a id="sym-257982"></a>

## FEditMeshMaterials_MaterialSetChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 496 · function

```
void FEditMeshMaterials_MaterialSetChange::Apply(UObject * Object)
```

AST · строки 496–500

```
498 Объявляет — UEditMeshMaterialsTool* Tool = CastChecked<UEditMeshMaterialsTool>(Object);
499 Вызывает Tool->ExternalUpdateMaterialSet(MaterialsAfter)
```

<a id="sym-257983"></a>

## FEditMeshMaterials_MaterialSetChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 502 · function

```
void FEditMeshMaterials_MaterialSetChange::Revert(UObject * Object)
```

AST · строки 502–506

```
504 Объявляет — UEditMeshMaterialsTool* Tool = CastChecked<UEditMeshMaterialsTool>(Object);
505 Вызывает Tool->ExternalUpdateMaterialSet(MaterialsBefore)
```

<a id="sym-257984"></a>

## FEditMeshMaterials_MaterialSetChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/EditMeshMaterialsTool.cpp, строка 508 · function

```
FString FEditMeshMaterials_MaterialSetChange::ToString() const
```

AST · строки 508–511

```
510 Возвращает FString(TEXT("MaterialSet Change"))
```

<a id="sym-257985"></a>

## UHarvestInstancesToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 37 · function

```
bool UHarvestInstancesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 37–51

```
39 Объявляет — int32 ValidTargets = 0;
42 Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, GetTargetRequirements(), [&ValidTargets](UActorComponent* Component) { if (Cast<UStaticMeshComponent>(Component)) { ValidTargets++; } })
50 Возвращает ValidTargets > 0
```

<a id="sym-257986"></a>

## UHarvestInstancesToolBuilder::CanBuildTool::__anonba5314e50102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 43 · function

```
UHarvestInstancesToolBuilder::CanBuildTool::__anonba5314e50102(UActorComponent* Component)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — [&ValidTargets]
44 Если (Cast<UStaticMeshComponent>(Component))
46   Операция — ValidTargets++
```

<a id="sym-257987"></a>

## UHarvestInstancesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 53 · function

```
UMultiSelectionMeshEditingTool * UHarvestInstancesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 53–57

```
55 Объявляет — UHarvestInstancesTool* NewTool = NewObject<UHarvestInstancesTool>(SceneState.ToolManager);
56 Возвращает NewTool
```

<a id="sym-257988"></a>

## UHarvestInstancesToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 59 · function

```
void UHarvestInstancesToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 59–72

```
61 Объявляет — TArray<TObjectPtr<UToolTarget>> Targets;
62 Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, GetTargetRequirements(), [this, &Targets, &SceneState](UActorComponent* Component) { if (Cast<UStaticMeshComponent>(Component)) { Targets.Add(SceneState.TargetManager->BuildTarget(Component, GetTargetRequirements())); } })
70 Вызывает NewTool->SetTargets(Targets)
71 Вызывает NewTool->SetWorld(SceneState.World)
```

<a id="sym-257989"></a>

## UHarvestInstancesToolBuilder::InitializeNewTool::__anonba5314e50202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 63 · function

```
UHarvestInstancesToolBuilder::InitializeNewTool::__anonba5314e50202(UActorComponent* Component)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [this, &Targets, &SceneState]
64 Если (Cast<UStaticMeshComponent>(Component))
66   Вызывает Targets.Add(SceneState.TargetManager->BuildTarget(Component, GetTargetRequirements()))
```

<a id="sym-257990"></a>

## UHarvestInstancesToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 74 · function

```
const FToolTargetTypeRequirements & UHarvestInstancesToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 74–81

```
76 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UPrimitiveComponentBackedTarget::StaticClass(), UAssetBackedTarget::StaticClass() });
80 Возвращает TypeRequirements
```

<a id="sym-257991"></a>

## UHarvestInstancesTool::UHarvestInstancesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 88 · function

```
UHarvestInstancesTool::UHarvestInstancesTool()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-257992"></a>

## UHarvestInstancesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 93 · function

```
void UHarvestInstancesTool::Setup()
```

AST · строки 93–115

```
95 Вызывает UInteractiveTool::Setup()
97 Записывает в OutputSettings значение NewObject<UHarvestInstancesTool_OutputSettings>()
98 Вызывает AddToolPropertySource(OutputSettings)
99 Вызывает OutputSettings->RestoreProperties(this)
100 Вызывает OutputSettings->WatchProperty(OutputSettings->bIncludeSingleInstances, [this](bool bNewValue) { UpdateInstanceSets(); })
102 Записывает в Settings значение NewObject<UHarvestInstancesToolSettings>()
103 Вызывает AddToolPropertySource(Settings)
104 Вызывает Settings->RestoreProperties(this)
106 Вызывает InitializeInstanceSets()
107 Вызывает UpdateInstanceSets()
109 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Harvest Instances"))
110 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartHarvestInstancesTool", "Harvest repeated StaticMesh Components from selected Actors into new InstancedStaticMeshComponents"), EToolMessageLevel::UserNotification)
114 Вызывает UpdateWarningMessages()
```

<a id="sym-257993"></a>

## UHarvestInstancesTool::Setup::__anonba5314e50302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 100 · function

```
UHarvestInstancesTool::Setup::__anonba5314e50302(bool bNewValue)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Вызывает UpdateInstanceSets()
```

<a id="sym-257994"></a>

## UHarvestInstancesTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 119 · function

```
void UHarvestInstancesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 119–128

```
121 Вызывает Settings->SaveProperties(this)
122 Вызывает OutputSettings->SaveProperties(this)
124 Если (ShutdownType == EToolShutdownType::Accept)
126   Вызывает EmitResults()
```

<a id="sym-257995"></a>

## UHarvestInstancesTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 133 · function

```
void UHarvestInstancesTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 133–159

```
135 Объявляет — FToolDataVisualizer LineRenderer;
136 Вызывает LineRenderer.BeginFrame(RenderAPI)
138 Если (Settings->bDrawBounds)
140   Объявляет — int Counter = 0;
141   Перебор — for (const FInstanceSet& InstanceSet : InstanceSets)
143     Объявляет — FColor SetColor = LinearColors::SelectFColor(Counter++);
144     Вызывает LineRenderer.SetLineParameters(FLinearColor(0.95f, 0.05f, 0.05f), 4.0)
145     Объявляет — FBox Bounds = InstanceSet.Bounds;
146     Обновляет Bounds.Min операцией -= с 5.0 * FVector::One()
147     Обновляет Bounds.Max операцией += с 5.0 * FVector::One()
149     Перебор — for (const FTransform& Transform : InstanceSet.WorldInstanceTransforms)
151       Вызывает LineRenderer.PushTransform(Transform)
152       Вызывает LineRenderer.DrawWireBox(Bounds, SetColor, 2.0, true)
153       Вызывает LineRenderer.PopTransform()
158 Вызывает LineRenderer.EndFrame()
```

<a id="sym-257996"></a>

## UHarvestInstancesTool::InitializeInstanceSets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 163 · function

```
void UHarvestInstancesTool::InitializeInstanceSets()
```

AST · строки 163–228

```
166 Вызывает this->SourceMeshes.Reset()
168 Объявляет — int32 NumTargets = Targets.Num();
169 Цикл — for (int32 TargetIdx = 0; TargetIdx < NumTargets; TargetIdx++)
171   Объявляет — UPrimitiveComponent* TargetComponent = UE::ToolTarget::GetTargetComponent(Targets[TargetIdx]);
172   Если ( UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(TargetComponent) )
174     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
175     Если (!StaticMesh)
175       Переходит к следующей итерации — continue;
176     Объявляет — TArray<UMaterialInterface*> InstanceMaterials = UE::ToolTarget::GetMaterialSet(Targets[TargetIdx], false).Materials;
178     Объявляет — FSourceMesh* UseSourceMesh = nullptr;
179     Цикл — for (int32 k = 0; k < SourceMeshes.Num() && UseSourceMesh == nullptr; ++k)
181       Если (SourceMeshes[k].Mesh == StaticMesh && SourceMeshes[k].InstanceMaterials == InstanceMaterials)
183         Записывает в UseSourceMesh значение &SourceMeshes[k]
186     Если (UseSourceMesh == nullptr)
188       Объявляет — FSourceMesh NewSourceMesh;
189       Записывает в NewSourceMesh.Mesh значение StaticMesh
190       Записывает в NewSourceMesh.InstanceMaterials значение InstanceMaterials
191       Вызывает SourceMeshes.Add(NewSourceMesh)
192       Записывает в UseSourceMesh значение &SourceMeshes.Last()
195     Вызывает UseSourceMesh->SourceComponents.Add(StaticMeshComponent)
197     Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent))
199       Объявляет — int32 NumInstances = ISMComponent->GetInstanceCount();
200       Цикл — for (int32 i = 0; i < NumInstances; ++i)
202         Если (ISMComponent->IsValidInstance(i))
204           Объявляет — FTransform InstanceWorldTransform;
205           Если (ensure(ISMComponent->GetInstanceTransform(i, InstanceWorldTransform, true)))
207             Вызывает UseSourceMesh->InstanceTransformsWorld.Add(InstanceWorldTransform)
212     Иначе
214       Объявляет — FTransform WorldTransform = UE::ToolTarget::GetLocalToWorldTransform(Targets[TargetIdx]);
215       Вызывает UseSourceMesh->InstanceTransformsWorld.Add(WorldTransform)
221 Цикл — for (int32 k = 0; k < SourceMeshes.Num(); ++k)
223   Если (SourceMeshes[k].InstanceTransformsWorld.Num() == 1)
225     Записывает в OutputSettings->bHaveLonerInstances значение true
```

<a id="sym-257997"></a>

## UHarvestInstancesTool::UpdateInstanceSets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 232 · function

```
void UHarvestInstancesTool::UpdateInstanceSets()
```

AST · строки 232–310

```
234 Объявляет — TArray<FSourceMesh> FilteredSourceMeshes = SourceMeshes;
237 Если (OutputSettings->bIncludeSingleInstances == false)
239   Цикл — for (int32 k = 0; k < FilteredSourceMeshes.Num(); ++k)
241     Если (FilteredSourceMeshes[k].InstanceTransformsWorld.Num() <= 1)
243       Вызывает FilteredSourceMeshes.RemoveAt(k)
244       Операция — k--
249 Вызывает InstanceSets.Reset()
250 Вызывает SourceActors.Reset()
251 Вызывает SourceComponents.Reset()
253 Объявляет — int32 NumInstanceSets = FilteredSourceMeshes.Num();
254 Записывает в OutputSettings->bHaveSingleInstanceSet значение (NumInstanceSets == 1)
256 Вызывает InstanceSets.SetNum(NumInstanceSets)
257 Цикл — for (int32 Index = 0; Index < NumInstanceSets; Index++)
259   Объявляет — FSourceMesh& SourceMesh = FilteredSourceMeshes[Index];
261   Объявляет — FInstanceSet& Element = InstanceSets[Index];
263   Записывает в Element.SourceComponents значение SourceMesh.SourceComponents
264   Перебор — for (UStaticMeshComponent* Component : Element.SourceComponents)
266     Вызывает Element.SourceActors.AddUnique(Component->GetOwner())
267     Вызывает SourceActors.AddUnique(Component->GetOwner())
268     Вызывает SourceComponents.Add(Component)
271   Записывает в Element.StaticMesh значение SourceMesh.Mesh
272   Записывает в Element.Bounds значение SourceMesh.Mesh->GetBoundingBox()
273   Записывает в Element.InstanceMaterials значение SourceMesh.InstanceMaterials
274   Записывает в Element.WorldInstanceTransforms значение SourceMesh.InstanceTransformsWorld
283 Объявляет — bool bFoundUnhandledComponent = false;
284 Перебор — for (AActor* SourceActor : SourceActors)
286   Вызывает SourceActor->ForEachComponent(true, [&](UActorComponent* Component) { if (bFoundUnhandledComponent) return; // only going to consider SceneComponents if (Cast<USceneComponent>(Component) == nullptr) return; if (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component)) { if (SourceComponents.Contains(PrimComponent)) { return; } } // for now skip editor-only Components as some editor systems (like navigation) apparently attach additional hidden Components to static meshes... if (Component->IsEditorOnly() == false) { bFoundUnhandledComponent = true; } })
308 Записывает в OutputSettings->bCanDeleteInputs значение (bFoundUnhandledComponent == false)
309 Вызывает UpdateWarningMessages()
```

<a id="sym-257998"></a>

## UHarvestInstancesTool::UpdateInstanceSets::__anonba5314e50402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 287 · function

```
UHarvestInstancesTool::UpdateInstanceSets::__anonba5314e50402(UActorComponent* Component)
```

Лямбда AST · строки 287–306

```
286 Захват лямбды — [&]
288 Если (bFoundUnhandledComponent)
288   Завершает вызов без значения
291 Если (Cast<USceneComponent>(Component) == nullptr)
291   Завершает вызов без значения
293 Если (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component))
295   Если (SourceComponents.Contains(PrimComponent))
297     Завершает вызов без значения
302 Если (Component->IsEditorOnly() == false)
304   Записывает в bFoundUnhandledComponent значение true
```

<a id="sym-257999"></a>

## UHarvestInstancesTool::UpdateWarningMessages

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 314 · function

```
void UHarvestInstancesTool::UpdateWarningMessages()
```

AST · строки 314–329

```
316 Объявляет — FTextBuilder WarningTextBuilder;
317 Если (OutputSettings->bCanDeleteInputs == false)
319   Вызывает WarningTextBuilder.AppendLine( LOCTEXT("CannotDeleteWarning", "Source Actors cannot be deleted because they contain additional Components that cannot be Instanced. "))
322 Если (bHaveNonUniformScaleElements)
324   Вызывает WarningTextBuilder.AppendLine( LOCTEXT("NonUniformScaleWarning", "Source Objects have Non-Uniform Scaling, which may prevent Instance Transforms from working correctly."))
328 Вызывает GetToolManager()->DisplayMessage(WarningTextBuilder.ToText(), EToolMessageLevel::UserWarning)
```

<a id="sym-258000"></a>

## UHarvestInstancesTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 332 · function

```
void UHarvestInstancesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 332–340

```
334 Если (PropertySet == Settings || PropertySet == OutputSettings)
336   Завершает вызов без значения
339 Вызывает OnParametersUpdated()
```

