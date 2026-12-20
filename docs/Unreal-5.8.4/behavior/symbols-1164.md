# Записи 1163001–1164000

[По модулям](README.md) · [Предыдущий том](symbols-1163.md) · [Следующий том](symbols-1165.md)

<a id="sym-1163001"></a>

## SRadialSlider::SetSliderHandleColor

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 227 · prototype

```
void SRadialSlider::SetSliderHandleColor(FSlateColor InSliderHandleColor)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162376)

Комментарий исходника

```
Set the SliderHandleColor attribute
```

<a id="sym-1163002"></a>

## SRadialSlider::SetCenterBackgroundColor

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 230 · prototype

```
void SRadialSlider::SetCenterBackgroundColor(FSlateColor InCenterHandleColor)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162377)

Комментарий исходника

```
Set the SliderHandleColor attribute
```

<a id="sym-1163003"></a>

## SRadialSlider::SetThickness

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 233 · prototype

```
void SRadialSlider::SetThickness(const float InThickness)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162385)

Комментарий исходника

```
Set the Thickness attribute. For backward compatibility, Thickness will be used for drawing instead of Style->BarThickness only if it has been set with this method,
```

<a id="sym-1163004"></a>

## SRadialSlider::GetStepSize

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 236 · prototype

```
float SRadialSlider::GetStepSize() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162378)

Комментарий исходника

```
Get the StepSize attribute
```

<a id="sym-1163005"></a>

## SRadialSlider::SetStepSize

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 239 · prototype

```
void SRadialSlider::SetStepSize(const TAttribute<float> & InStepSize)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162379)

Комментарий исходника

```
Set the StepSize attribute
```

<a id="sym-1163006"></a>

## SRadialSlider::SetMouseUsesStep

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 242 · prototype

```
void SRadialSlider::SetMouseUsesStep(bool MouseUsesStep)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162380)

Комментарий исходника

```
Set the MouseUsesStep attribute
```

<a id="sym-1163007"></a>

## SRadialSlider::SetRequiresControllerLock

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 245 · prototype

```
void SRadialSlider::SetRequiresControllerLock(bool RequiresControllerLock)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162381)

Комментарий исходника

```
Set the RequiresControllerLock attribute
```

<a id="sym-1163008"></a>

## SRadialSlider::SetUseVerticalDrag

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 248 · prototype

```
void SRadialSlider::SetUseVerticalDrag(bool UseVerticalDrag)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162382)

Комментарий исходника

```
Set the UseVerticalDrag attribute
```

<a id="sym-1163009"></a>

## SRadialSlider::SetShowSliderHandle

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 251 · prototype

```
void SRadialSlider::SetShowSliderHandle(bool ShowSliderHandle)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162383)

Комментарий исходника

```
Set the ShowSliderHandle attribute
```

<a id="sym-1163010"></a>

## SRadialSlider::SetShowSliderHand

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 254 · prototype

```
void SRadialSlider::SetShowSliderHand(bool ShowSliderHand)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162384)

Комментарий исходника

```
Set the ShowSliderHand attribute
```

<a id="sym-1163011"></a>

## SRadialSlider::OnPaint

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 260 · prototype

```
int32 SRadialSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162338)

<a id="sym-1163012"></a>

## SRadialSlider::ComputeDesiredSize

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 261 · prototype

```
FVector2D SRadialSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162340)

<a id="sym-1163013"></a>

## SRadialSlider::OnMouseButtonDown

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 262 · prototype

```
FReply SRadialSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162350)

<a id="sym-1163014"></a>

## SRadialSlider::OnMouseButtonUp

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 263 · prototype

```
FReply SRadialSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162351)

<a id="sym-1163015"></a>

## SRadialSlider::OnMouseMove

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 264 · prototype

```
FReply SRadialSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162352)

<a id="sym-1163016"></a>

## SRadialSlider::OnTouchStarted

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 265 · prototype

```
FReply SRadialSlider::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162353)

<a id="sym-1163017"></a>

## SRadialSlider::OnTouchMoved

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 266 · prototype

```
FReply SRadialSlider::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162354)

<a id="sym-1163018"></a>

## SRadialSlider::OnTouchEnded

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 267 · prototype

```
FReply SRadialSlider::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162355)

<a id="sym-1163019"></a>

## SRadialSlider::OnKeyDown

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 268 · prototype

```
FReply SRadialSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162346)

<a id="sym-1163020"></a>

## SRadialSlider::OnKeyUp

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 269 · prototype

```
FReply SRadialSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162347)

<a id="sym-1163021"></a>

## SRadialSlider::OnFocusLost

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 270 · prototype

```
void SRadialSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162348)

<a id="sym-1163022"></a>

## SRadialSlider::OnNavigation

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 271 · prototype

```
FNavigationReply SRadialSlider::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162345)

<a id="sym-1163023"></a>

## SRadialSlider::SupportsKeyboardFocus

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 273 · prototype

```
bool SRadialSlider::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162343)

<a id="sym-1163024"></a>

## SRadialSlider::IsInteractable

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 274 · prototype

```
bool SRadialSlider::IsInteractable() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162342)

<a id="sym-1163025"></a>

## SRadialSlider::CreateAccessibleWidget

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 276 · prototype

```
TSharedRef<FSlateAccessibleWidget> SRadialSlider::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162386)

<a id="sym-1163026"></a>

## SRadialSlider::IsLocked

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 280 · prototype

```
bool SRadialSlider::IsLocked() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162341)

Комментарий исходника

```
@return Is the handle locked or not? Defaults to false
```

<a id="sym-1163027"></a>

## SRadialSlider::CommitValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 289 · prototype

```
void SRadialSlider::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162356)

Комментарий исходника

```
Commits the specified slider value.

@param NewValue The value to commit.
```

<a id="sym-1163028"></a>

## SRadialSlider::PositionToValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 298 · prototype

```
float SRadialSlider::PositionToValue(const FGeometry & MyGeometry,const FVector2D & AbsolutePosition)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162358)

Комментарий исходника

```
Calculates the new value based on the given absolute coordinates.

@param MyGeometry The slider's geometry.
@param AbsolutePosition The absolute position of the slider.
@return The new value.
```

<a id="sym-1163029"></a>

## SRadialSlider::GetBarImage

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 300 · prototype

```
const FSlateBrush * SRadialSlider::GetBarImage() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162359)

<a id="sym-1163030"></a>

## SRadialSlider::GetThumbImage

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 301 · prototype

```
const FSlateBrush * SRadialSlider::GetThumbImage() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162360)

<a id="sym-1163031"></a>

## SRadialSlider::ResetControllerState

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 390 · prototype

```
void SRadialSlider::ResetControllerState()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162344)

Комментарий исходника

```
Resets controller input state. Fires delegates.
```

<a id="sym-1163032"></a>

## SRadialSlider::GetAngleFromPosition

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 393 · prototype

```
float SRadialSlider::GetAngleFromPosition(const FGeometry & MyGeometry,const FVector2D & AbsolutePosition)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162357)

Комментарий исходника

```
Helper function to convert Absolute Position to Angle
```

<a id="sym-1163033"></a>

## SRadialSlider::OnInputStarted

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 396 · prototype

```
void SRadialSlider::OnInputStarted(const FGeometry & MyGeometry,const FVector2D & InputAbsolutePosition)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162349)

Комментарий исходника

```
Called on Mouse / Touch input to cache relevant properties
```

<a id="sym-1163034"></a>

## SRadialSlider::AddSliderPointToArray

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 399 · prototype

```
void SRadialSlider::AddSliderPointToArray(TArray<FVector2D> & SliderPoints,const bool bIsUnique,const FVector2D & SliderPoint) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162339)

Комментарий исходника

```
Helper function for adding slider points to a slider points array
```

<a id="sym-1163035"></a>

## IMPLEMENT_MODULE

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FAdvertising,Advertising)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163036"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAdvertising,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1163037"></a>

## FAdvertising::FAdvertising

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 10 · function

```
FAdvertising::FAdvertising()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1163038"></a>

## FAdvertising::~FAdvertising

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 14 · function

```
FAdvertising::~FAdvertising()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1163039"></a>

## FAdvertising::GetAdvertisingProvider

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 18 · function

```
IAdvertisingProvider * FAdvertising::GetAdvertisingProvider(const FName & ProviderName)
```

AST · строки 18–39

```
21 Если ( ProviderName != NAME_None )
23   Объявляет — IAdvertisingProvider * Module = FModuleManager::Get().LoadModulePtr<IAdvertisingProvider>(ProviderName);
24   Если ( Module != NULL )
26     Вызывает UE_LOGF(LogAdvertising, Log, "Creating Advertising provider %ls", *ProviderName.ToString())
27     Возвращает Module
29   Иначе
31     Вызывает UE_LOGF(LogAdvertising, Warning, "Failed to find Advertising provider named %ls.", *ProviderName.ToString())
34 Иначе
36   Вызывает UE_LOGF(LogAdvertising, Warning, "GetAdvertisingProvider called with a module name of None.")
38 Возвращает NULL
```

<a id="sym-1163040"></a>

## FAdvertising::StartupModule

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 41 · function

```
void FAdvertising::StartupModule()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1163041"></a>

## FAdvertising::ShutdownModule

Source/Runtime/Advertising/Advertising/Private/Advertising.cpp, строка 45 · function

```
void FAdvertising::ShutdownModule()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1163042"></a>

## FAdvertising::FAdvertising

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 25 · prototype

```
FAdvertising::FAdvertising()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163037)

<a id="sym-1163043"></a>

## FAdvertising::~FAdvertising

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 26 · prototype

```
FAdvertising::~FAdvertising()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163038)

<a id="sym-1163044"></a>

## FAdvertising::Get

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 34 · function

```
FAdvertising & FAdvertising::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked< FAdvertising >( "Advertising" )
```

<a id="sym-1163045"></a>

## FAdvertising::IsAvailable

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 44 · function

```
bool FAdvertising::IsAvailable()
```

AST · строки 44–47

```
46 Возвращает FModuleManager::Get().IsModuleLoaded( "Advertising" )
```

<a id="sym-1163046"></a>

## FAdvertising::GetDefaultProviderName

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 49 · function

```
FName FAdvertising::GetDefaultProviderName()
```

AST · строки 49–54

```
51 Объявляет — FString ProviderName;
52 Вызывает GConfig->GetString( TEXT( "Advertising" ), TEXT( "DefaultProviderName" ), ProviderName, GEngineIni )
53 Возвращает FName( *ProviderName )
```

<a id="sym-1163047"></a>

## FAdvertising::GetAdvertisingProvider

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 56 · prototype

```
IAdvertisingProvider * FAdvertising::GetAdvertisingProvider(const FName & ProviderName)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163039)

<a id="sym-1163048"></a>

## FAdvertising::GetDefaultProvider

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 58 · function

```
IAdvertisingProvider * FAdvertising::GetDefaultProvider()
```

AST · строки 58–61

```
60 Возвращает GetAdvertisingProvider( GetDefaultProviderName() )
```

<a id="sym-1163049"></a>

## FAdvertising::StartupModule

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 64 · prototype

```
void FAdvertising::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163040)

<a id="sym-1163050"></a>

## FAdvertising::ShutdownModule

Source/Runtime/Advertising/Advertising/Public/Advertising.h, строка 65 · prototype

```
void FAdvertising::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163041)

<a id="sym-1163051"></a>

## IAdvertisingProvider::ShowAdBanner

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 12 · prototype

```
void IAdvertisingProvider::ShowAdBanner(bool bShowOnBottomOfScreen,int32 adID)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163052"></a>

## IAdvertisingProvider::HideAdBanner

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 13 · prototype

```
void IAdvertisingProvider::HideAdBanner()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163053"></a>

## IAdvertisingProvider::CloseAdBanner

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 14 · prototype

```
void IAdvertisingProvider::CloseAdBanner()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163054"></a>

## IAdvertisingProvider::LoadInterstitialAd

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 15 · prototype

```
void IAdvertisingProvider::LoadInterstitialAd(int32 adID)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163055"></a>

## IAdvertisingProvider::IsInterstitialAdAvailable

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 16 · prototype

```
bool IAdvertisingProvider::IsInterstitialAdAvailable()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163056"></a>

## IAdvertisingProvider::IsInterstitialAdRequested

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 17 · prototype

```
bool IAdvertisingProvider::IsInterstitialAdRequested()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163057"></a>

## IAdvertisingProvider::ShowInterstitialAd

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 18 · prototype

```
void IAdvertisingProvider::ShowInterstitialAd()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163058"></a>

## IAdvertisingProvider::GetAdIDCount

Source/Runtime/Advertising/Advertising/Public/Interfaces/IAdvertisingProvider.h, строка 19 · prototype

```
int32 IAdvertisingProvider::GetAdIDCount()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163059"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAdvertising,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1163060"></a>

## IMPLEMENT_MODULE

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAndroidAdvertisingProvider,AndroidAdvertising)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163061"></a>

## FAndroidAdvertisingProvider::ShowAdBanner

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 13 · function

```
void FAndroidAdvertisingProvider::ShowAdBanner(bool bShowOnBottomOfScreen,int32 adID)
```

AST · строки 13–32

```
15 Объявляет — extern void AndroidThunkCpp_ShowAdBanner(const FString&, bool);
17 Объявляет — TArray<FString> AdUnitIDs;
18 Объявляет — int32 count = GConfig->GetArray(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("AdMobAdUnitIDs"), AdUnitIDs, GEngineIni);
20 Если (count == 0)
23   Объявляет — FString AdUnitID;
24   Объявляет — bool found = GConfig->GetString(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("AdMobAdUnitID"), AdUnitID, GEngineIni);
25   Если (found && !AdUnitID.IsEmpty())
26     Вызывает AndroidThunkCpp_ShowAdBanner(AdUnitID, bShowOnBottomOfScreen)
27   Завершает вызов без значения
30 Если (adID >= 0 && adID < count && !AdUnitIDs[adID].IsEmpty())
31   Вызывает AndroidThunkCpp_ShowAdBanner(AdUnitIDs[adID], bShowOnBottomOfScreen)
```

<a id="sym-1163062"></a>

## FAndroidAdvertisingProvider::HideAdBanner

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 34 · function

```
void FAndroidAdvertisingProvider::HideAdBanner()
```

AST · строки 34–38

```
36 Объявляет — extern void AndroidThunkCpp_HideAdBanner();
37 Вызывает AndroidThunkCpp_HideAdBanner()
```

<a id="sym-1163063"></a>

## FAndroidAdvertisingProvider::CloseAdBanner

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 40 · function

```
void FAndroidAdvertisingProvider::CloseAdBanner()
```

AST · строки 40–44

```
42 Объявляет — extern void AndroidThunkCpp_CloseAdBanner();
43 Вызывает AndroidThunkCpp_CloseAdBanner()
```

<a id="sym-1163064"></a>

## FAndroidAdvertisingProvider::GetAdIDCount

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 46 · function

```
int32 FAndroidAdvertisingProvider::GetAdIDCount()
```

AST · строки 46–52

```
48 Объявляет — TArray<FString> AdUnitIDs;
49 Объявляет — int32 count = GConfig->GetArray(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("AdMobAdUnitIDs"), AdUnitIDs, GEngineIni);
51 Возвращает count
```

<a id="sym-1163065"></a>

## FAndroidAdvertisingProvider::LoadInterstitialAd

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 54 · function

```
void FAndroidAdvertisingProvider::LoadInterstitialAd(int32 adID)
```

AST · строки 54–75

```
56 Объявляет — extern void AndroidThunkCpp_LoadInterstitialAd(const FString&);
58 Объявляет — TArray<FString> AdUnitIDs;
59 Объявляет — int32 count = GConfig->GetArray(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("AdMobAdUnitIDs"), AdUnitIDs, GEngineIni);
61 Если (count == 0)
64   Объявляет — FString AdUnitID;
65   Объявляет — bool found = GConfig->GetString(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("AdMobAdUnitID"), AdUnitID, GEngineIni);
66   Если (found && !AdUnitID.IsEmpty())
67     Вызывает AndroidThunkCpp_LoadInterstitialAd(AdUnitID)
68   Завершает вызов без значения
71 Если (adID >= 0 && adID < count && !AdUnitIDs[adID].IsEmpty())
73   Вызывает AndroidThunkCpp_LoadInterstitialAd(AdUnitIDs[adID])
```

<a id="sym-1163066"></a>

## FAndroidAdvertisingProvider::IsInterstitialAdAvailable

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 77 · function

```
bool FAndroidAdvertisingProvider::IsInterstitialAdAvailable()
```

AST · строки 77–82

```
79 Объявляет — extern bool AndroidThunkCpp_IsInterstitialAdAvailable();
81 Возвращает AndroidThunkCpp_IsInterstitialAdAvailable()
```

<a id="sym-1163067"></a>

## FAndroidAdvertisingProvider::IsInterstitialAdRequested

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 84 · function

```
bool FAndroidAdvertisingProvider::IsInterstitialAdRequested()
```

AST · строки 84–89

```
86 Объявляет — extern bool AndroidThunkCpp_IsInterstitialAdRequested();
88 Возвращает AndroidThunkCpp_IsInterstitialAdRequested()
```

<a id="sym-1163068"></a>

## FAndroidAdvertisingProvider::ShowInterstitialAd

Source/Runtime/Advertising/Android/AndroidAdvertising/Private/AndroidAdvertising.cpp, строка 91 · function

```
void FAndroidAdvertisingProvider::ShowInterstitialAd()
```

AST · строки 91–96

```
93 Объявляет — extern void AndroidThunkCpp_ShowInterstitialAd();
95 Вызывает AndroidThunkCpp_ShowInterstitialAd()
```

<a id="sym-1163069"></a>

## FAndroidAdvertisingProvider::ShowAdBanner

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 11 · prototype

```
void FAndroidAdvertisingProvider::ShowAdBanner(bool bShowOnBottomOfScreen,int32 adID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163061)

<a id="sym-1163070"></a>

## FAndroidAdvertisingProvider::HideAdBanner

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 12 · prototype

```
void FAndroidAdvertisingProvider::HideAdBanner()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163062)

<a id="sym-1163071"></a>

## FAndroidAdvertisingProvider::CloseAdBanner

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 13 · prototype

```
void FAndroidAdvertisingProvider::CloseAdBanner()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163063)

<a id="sym-1163072"></a>

## FAndroidAdvertisingProvider::LoadInterstitialAd

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 15 · prototype

```
void FAndroidAdvertisingProvider::LoadInterstitialAd(int32 adID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163065)

<a id="sym-1163073"></a>

## FAndroidAdvertisingProvider::IsInterstitialAdAvailable

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 16 · prototype

```
bool FAndroidAdvertisingProvider::IsInterstitialAdAvailable()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163066)

<a id="sym-1163074"></a>

## FAndroidAdvertisingProvider::IsInterstitialAdRequested

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 17 · prototype

```
bool FAndroidAdvertisingProvider::IsInterstitialAdRequested()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163067)

<a id="sym-1163075"></a>

## FAndroidAdvertisingProvider::ShowInterstitialAd

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 18 · prototype

```
void FAndroidAdvertisingProvider::ShowInterstitialAd()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163068)

<a id="sym-1163076"></a>

## FAndroidAdvertisingProvider::GetAdIDCount

Source/Runtime/Advertising/Android/AndroidAdvertising/Public/AndroidAdvertising.h, строка 20 · prototype

```
int32 FAndroidAdvertisingProvider::GetAdIDCount()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163064)

<a id="sym-1163077"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Advertising/IOS/IOSAdvertising/Private/IOSAdvertising.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAdvertising,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1163078"></a>

## IMPLEMENT_MODULE

Source/Runtime/Advertising/IOS/IOSAdvertising/Private/IOSAdvertising.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FIOSAdvertisingProvider,IOSAdvertising)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163079"></a>

## FIOSAdvertisingProvider::ShowAdBanner

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 12 · function

```
void FIOSAdvertisingProvider::ShowAdBanner(bool bShowOnBottomOfScreen,int32 AdID)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1163080"></a>

## FIOSAdvertisingProvider::HideAdBanner

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 13 · function

```
void FIOSAdvertisingProvider::HideAdBanner()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1163081"></a>

## FIOSAdvertisingProvider::CloseAdBanner

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 14 · function

```
void FIOSAdvertisingProvider::CloseAdBanner()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1163082"></a>

## FIOSAdvertisingProvider::GetAdIDCount

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 15 · function

```
int32 FIOSAdvertisingProvider::GetAdIDCount()
```

AST · строки 15–15

```
15 Возвращает -1
```

<a id="sym-1163083"></a>

## FIOSAdvertisingProvider::LoadInterstitialAd

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 16 · function

```
void FIOSAdvertisingProvider::LoadInterstitialAd(int32 adID)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1163084"></a>

## FIOSAdvertisingProvider::IsInterstitialAdAvailable

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 17 · function

```
bool FIOSAdvertisingProvider::IsInterstitialAdAvailable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-1163085"></a>

## FIOSAdvertisingProvider::IsInterstitialAdRequested

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 18 · function

```
bool FIOSAdvertisingProvider::IsInterstitialAdRequested()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-1163086"></a>

## FIOSAdvertisingProvider::ShowInterstitialAd

Source/Runtime/Advertising/IOS/IOSAdvertising/Public/IOSAdvertising.h, строка 19 · function

```
void FIOSAdvertisingProvider::ShowInterstitialAd()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1163087"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogAnalytics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1163088"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAnalytics,Analytics)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163089"></a>

## FAnalytics::FAnalytics

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 12 · function

```
FAnalytics::FAnalytics()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1163090"></a>

## FAnalytics::~FAnalytics

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 16 · function

```
FAnalytics::~FAnalytics()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1163091"></a>

## FAnalytics::CreateAnalyticsProvider

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 21 · function

```
TSharedPtr<IAnalyticsProvider> FAnalytics::CreateAnalyticsProvider(const FName & ProviderModuleName,const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

AST · строки 21–42

```
24 Если (ProviderModuleName != NAME_None)
26   Объявляет — IAnalyticsProviderModule* Module = FModuleManager::Get().LoadModulePtr<IAnalyticsProviderModule>(ProviderModuleName);
27   Если (Module != NULL)
29     Вызывает UE_LOGF(LogAnalytics, Log, "Creating configured Analytics provider %ls", *ProviderModuleName.ToString())
30     Возвращает Module->CreateAnalyticsProvider(GetConfigValue)
32   Иначе
34     Вызывает UE_LOGF(LogAnalytics, Warning, "Failed to find Analytics provider named %ls.", *ProviderModuleName.ToString())
37 Иначе
39   Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider called with a module name of None.")
41 Возвращает NULL
```

<a id="sym-1163092"></a>

## FAnalytics::CreateAnalyticsTracer

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 44 · function

```
TSharedPtr<IAnalyticsTracer> FAnalytics::CreateAnalyticsTracer()
```

AST · строки 44–47

```
46 Возвращает MakeShared<FAnalyticsTracer>()
```

<a id="sym-1163093"></a>

## FAnalytics::GetConfigValueFromIni

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 49 · function

```
FString FAnalytics::GetConfigValueFromIni(const FString & IniName,const FString & SectionName,const FString & KeyName,bool bIsRequired)
```

AST · строки 49–57

```
51 Объявляет — FString Result;
52 Если (!GConfig->GetString(*SectionName, *KeyName, Result, IniName) && bIsRequired)
54   Вызывает UE_LOGF(LogAnalytics, Verbose, "Analytics missing Key %ls from %ls[%ls].", *KeyName, *IniName, *SectionName)
56 Возвращает Result
```

<a id="sym-1163094"></a>

## FAnalytics::WriteConfigValueToIni

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 59 · function

```
void FAnalytics::WriteConfigValueToIni(const FString & IniName,const FString & SectionName,const FString & KeyName,const FString & Value)
```

Передаёт управление GConfig->SetString с аргументами *SectionName, *KeyName, *Value, *IniName. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает GConfig->SetString(*SectionName, *KeyName, *Value, *IniName)
```

<a id="sym-1163095"></a>

## FAnalytics::StartupModule

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 65 · function

```
void FAnalytics::StartupModule()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1163096"></a>

## FAnalytics::ShutdownModule

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 69 · function

```
void FAnalytics::ShutdownModule()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1163097"></a>

## GetAnalyticsBuildType

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 73 · function

```
EAnalyticsBuildType GetAnalyticsBuildType()
```

AST · строки 73–90

```
77 Объявляет — bool bIsRelease = false;
78 Ветка препроцессора — #if UE_BUILD_SHIPPING
79   Записывает в bIsRelease значение true
81 Если (bIsRelease)
81   Возвращает EAnalyticsBuildType::Release
83 Возвращает FParse::Param(FCommandLine::Get(), TEXT("DEBUGANALYTICS")) ? EAnalyticsBuildType::Debug : FParse::Param(FCommandLine::Get(), TEXT("TESTANALYTICS")) ? EAnalyticsBuildType::Test : FParse::Param(FCommandLine::Get(), TEXT("RELEASEANALYTICS")) ? EAnalyticsBuildType::Release : EAnalyticsBuildType::Development
```

<a id="sym-1163098"></a>

## AnalyticsBuildTypeToString

Source/Runtime/Analytics/Analytics/Private/Analytics.cpp, строка 92 · function

```
const TCHAR * AnalyticsBuildTypeToString(EAnalyticsBuildType Type)
```

AST · строки 92–105

```
94 Выбор ветви — switch (Type)
96   Ветка EAnalyticsBuildType::Development
96     Возвращает TEXT("Development")
97   Ветка EAnalyticsBuildType::Test
97     Возвращает TEXT("Test")
98   Ветка EAnalyticsBuildType::Debug
98     Возвращает TEXT("Debug")
99   Ветка EAnalyticsBuildType::Release
99     Возвращает TEXT("Release")
100   Ветка default
101     Выходит из ближайшего цикла или switch — break;
104 Возвращает TEXT("Undefined")
```

<a id="sym-1163099"></a>

## AnalyticsPropertyStoreUtils::SetValue

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 34 · function

```
IAnalyticsPropertyStore::EStatusCode AnalyticsPropertyStoreUtils::SetValue(TGetter && GetterFn,TSetter && SetterFn,const T & ProposedValue,TCompare && ConditionFn)
```

AST · строки 34–51

```
36 Объявляет — T ActualValue;
37 Объявляет — IAnalyticsPropertyStore::EStatusCode Status = GetterFn(ActualValue);
38 Если (Status == IAnalyticsPropertyStore::EStatusCode::Success || Status == IAnalyticsPropertyStore::EStatusCode::NotFound)
41   Если (ConditionFn(Status == IAnalyticsPropertyStore::EStatusCode::NotFound ? nullptr : &ActualValue, ProposedValue))
43     Возвращает SetterFn(ProposedValue)
45   Иначе
47     Возвращает IAnalyticsPropertyStore::EStatusCode::Declined
50 Возвращает Status
```

<a id="sym-1163100"></a>

## AnalyticsPropertyStoreUtils::UpdateValue

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 55 · function

```
IAnalyticsPropertyStore::EStatusCode AnalyticsPropertyStoreUtils::UpdateValue(TGetter && GetterFn,TSetter && SetterFn,TCompare && UpdateFn)
```

AST · строки 55–72

```
57 Объявляет — T Value;
58 Объявляет — IAnalyticsPropertyStore::EStatusCode Status = GetterFn(Value);
59 Если (Status == IAnalyticsPropertyStore::EStatusCode::Success)
62   Если (UpdateFn(Value))
64     Возвращает SetterFn(Value)
66   Иначе
68     Возвращает IAnalyticsPropertyStore::EStatusCode::Declined
71 Возвращает Status
```

<a id="sym-1163101"></a>

## FAnalyticsPropertyStore::FAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 76 · function

```
FAnalyticsPropertyStore::FAnalyticsPropertyStore()
```

AST · строки 76–80

```
77 Инициализирует — : StorageWriter(StorageBuf) , StorageReader(StorageBuf)
79 Пустое тело функции.
```

<a id="sym-1163102"></a>

## FAnalyticsPropertyStore::~FAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 82 · function

```
FAnalyticsPropertyStore::~FAnalyticsPropertyStore()
```

AST · строки 82–101

```
84 Если (AutoRTFM::IsClosed())
88   Вызывает AutoRTFM::PopAllOnCommitHandlers(this)
89   Вызывает ensure(!"Destroying FAnalyticsPropertyStore from within a transaction!")
91 Иначе
94   Объявляет — UE::TScopeLock Lock(StoreLock);
95   Если (FlushTask.IsValid())
97     Вызывает FlushTask->EnsureCompletion()
98     Вызывает FlushTask.Reset()
```

<a id="sym-1163103"></a>

## FAnalyticsPropertyStore::Reset

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 103 · function

```
void FAnalyticsPropertyStore::Reset()
```

AST · строки 103–117

```
106 Если (FlushTask.IsValid())
108   Вызывает FlushTask->EnsureCompletion()
109   Вызывает FlushTask.Reset()
112 Вызывает FileHandle.Reset()
113 Вызывает NameOffsetMap.Reset()
114 Вызывает StorageBuf.Empty(StorageBuf.Num())
115 Вызывает StorageReader.Seek(0)
116 Вызывает StorageWriter.Seek(0)
```

<a id="sym-1163104"></a>

## FAnalyticsPropertyStore::Create

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 119 · function

```
bool FAnalyticsPropertyStore::Create(const FString & Pathname,uint32 CapacityHint)
```

AST · строки 119–141

```
121 Объявляет — UE::TScopeLock Lock(StoreLock);
124 Вызывает Reset()
126 Записывает в CapacityHint значение FMath::Max(static_cast<uint32>(sizeof(AnalyticsPropertyStoreUtils::FAnalyticsStoreFileHeader)), CapacityHint)
127 Объявляет — uint32 ReservedSize = FMath::Min(CapacityHint, 2u * 1024 * 1024);
128 Вызывает StorageBuf.Reserve(ReservedSize - sizeof(AnalyticsPropertyStoreUtils::FAnalyticsStoreFileHeader))
131 Записывает в FileHandle значение TUniquePtr<IFileHandle>(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*Pathname, /*bAppend*/false, /*bAllowRead*/false))
132 Если (!FileHandle)
134   Возвращает false
138 Объявляет — uint8 Dummy = 0;
139 Вызывает FileHandle->Seek(ReservedSize - sizeof(Dummy))
140 Возвращает FileHandle->Write(&Dummy, sizeof(Dummy))
```

<a id="sym-1163105"></a>

## FAnalyticsPropertyStore::Load

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 143 · function

```
bool FAnalyticsPropertyStore::Load(const FString & Pathname)
```

AST · строки 143–284

```
145 Объявляет — UE::TScopeLock Lock(StoreLock);
148 Вызывает Reset()
151 Объявляет — TUniquePtr<IFileHandle> ScopedFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*Pathname, /*bAppend*/true, /*bAllowRead*/true));
152 Если (!ScopedFileHandle)
154   Возвращает false
158 Объявляет — int64 FileSize = ScopedFileHandle->Size();
159 Если (FileSize < sizeof(AnalyticsPropertyStoreUtils::FAnalyticsStoreFileHeader))
161   Возвращает false
165 Вызывает ScopedFileHandle->Seek(0)
166 Объявляет — AnalyticsPropertyStoreUtils::FAnalyticsStoreFileHeader FileHeader;
167 Вызывает ScopedFileHandle->Read(reinterpret_cast<uint8*>(&FileHeader), sizeof(FileHeader))
170 Если (FileHeader.Version != AnalyticsPropertyStoreUtils::StoreFormatVersion)
172   Возвращает false
176 Вызывает StorageBuf.Empty(FileHeader.DataSize)
177 Вызывает StorageBuf.AddUninitialized(FileHeader.DataSize)
178 Вызывает ScopedFileHandle->Read(StorageBuf.GetData(), FileHeader.DataSize)
181 Объявляет — uint8 Checksum[AnalyticsPropertyStoreUtils::Md5DigestSize];
182 Объявляет — FMD5 Md5;
183 Вызывает Md5.Update(StorageBuf.GetData(), StorageBuf.Num())
184 Вызывает Md5.Final(Checksum)
187 Если (FMemory::Memcmp(FileHeader.Checksum, Checksum, AnalyticsPropertyStoreUtils::Md5DigestSize) != 0)
189   Возвращает false
193 Объявляет — FString Key;
194 Объявляет — uint32 Offset;
195 Цикл с условием — while (StorageReader.Tell() < StorageReader.TotalSize())
198   Записывает в Offset значение static_cast<uint32>(StorageReader.Tell())
201   Объявляет — ETypeCode TypeCode;
202   Вызывает StorageReader.Serialize(&TypeCode, sizeof(ETypeCode))
204   Выбор ветви — switch (RawType(TypeCode))
206     Ветка ETypeCode::I32
207     Ветка ETypeCode::U32
208     Ветка ETypeCode::Flt
210       Операция — static_assert(sizeof(uint32) == sizeof(int32) && sizeof(uint32) == sizeof(float), "Incompatible data size");
211       Вызывает StorageReader.Seek(StorageReader.Tell() + sizeof(uint32))
212       Операция — StorageReader << Key
213       Если (Key.IsEmpty())
215         Возвращает false
217       Иначе
217         Если (!IsDead(TypeCode))
219           Вызывает NameOffsetMap.Emplace(Key, Offset)
221       Выходит из ближайшего цикла или switch — break;
224     Ветка ETypeCode::I64
225     Ветка ETypeCode::U64
226     Ветка ETypeCode::Dbl
227     Ветка ETypeCode::Date
229       Операция — static_assert(sizeof(uint64) == sizeof(int64) && sizeof(uint64) == sizeof(double) && sizeof(uint64) == sizeof(decltype(static_cast<FDateTime*>(nullptr)->GetTicks())), "Incompatible data size");
230       Вызывает StorageReader.Seek(StorageReader.Tell() + sizeof(uint64))
231       Операция — StorageReader << Key
232       Если (Key.IsEmpty())
234         Возвращает false
236       Иначе
236         Если (!IsDead(TypeCode))
238           Вызывает NameOffsetMap.Emplace(Key, Offset)
240       Выходит из ближайшего цикла или switch — break;
243     Ветка ETypeCode::Bool
245       Вызывает StorageReader.Seek(StorageReader.Tell() + sizeof(bool))
246       Операция — StorageReader << Key
247       Если (Key.IsEmpty())
249         Возвращает false
251       Иначе
251         Если (!IsDead(TypeCode))
253           Вызывает NameOffsetMap.Emplace(Key, Offset)
255       Выходит из ближайшего цикла или switch — break;
258     Ветка ETypeCode::Str
260       Объявляет — uint32 CapacityInBytes;
261       Вызывает StorageReader.Seek(StorageReader.Tell() + sizeof(uint32))
262       Вызывает StorageReader.Serialize(&CapacityInBytes, sizeof(CapacityInBytes))
263       Вызывает StorageReader.Seek(StorageReader.Tell() + CapacityInBytes)
264       Операция — StorageReader << Key
265       Если (Key.IsEmpty())
267         Возвращает false
269       Иначе
269         Если (!IsDead(TypeCode))
271           Вызывает NameOffsetMap.Emplace(Key, Offset)
273       Выходит из ближайшего цикла или switch — break;
276     Ветка default
277       Выходит из ближайшего цикла или switch — break;
282 Записывает в FileHandle значение MoveTemp(ScopedFileHandle)
283 Возвращает true
```

<a id="sym-1163106"></a>

## FAnalyticsPropertyStore::Num

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 286 · function

```
uint32 FAnalyticsPropertyStore::Num() const
```

AST · строки 286–290

```
288 Объявляет — UE::TScopeLock Lock(StoreLock);
289 Возвращает NameOffsetMap.Num()
```

<a id="sym-1163107"></a>

## FAnalyticsPropertyStore::Contains

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 292 · function

```
bool FAnalyticsPropertyStore::Contains(const FString & Key) const
```

AST · строки 292–296

```
294 Объявляет — UE::TScopeLock Lock(StoreLock);
295 Возвращает NameOffsetMap.Contains(Key)
```

<a id="sym-1163108"></a>

## FAnalyticsPropertyStore::Remove

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 298 · function

```
bool FAnalyticsPropertyStore::Remove(const FString & Key)
```

AST · строки 298–315

```
300 Объявляет — UE::TScopeLock Lock(StoreLock);
301 Объявляет — uint32 Offset;
302 Если (NameOffsetMap.RemoveAndCopyValue(Key, Offset))
305   Объявляет — ETypeCode TypeCode;
306   Вызывает StorageReader.Seek(Offset)
307   Вызывает StorageReader.Serialize(&TypeCode, sizeof(ETypeCode))
308   Обновляет TypeCode операцией |= с ETypeCode::Dead
309   Вызывает StorageWriter.Seek(Offset)
310   Вызывает StorageWriter.Serialize(&TypeCode, sizeof(ETypeCode))
311   Записывает в bFragmented значение true
312   Возвращает true
314 Возвращает false
```

<a id="sym-1163109"></a>

## FAnalyticsPropertyStore::RemoveAll

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 317 · function

```
void FAnalyticsPropertyStore::RemoveAll()
```

AST · строки 317–325

```
319 Объявляет — UE::TScopeLock Lock(StoreLock);
320 Вызывает NameOffsetMap.Reset()
321 Вызывает StorageReader.Seek(0)
322 Вызывает StorageWriter.Seek(0)
323 Вызывает StorageBuf.Empty(StorageBuf.Num())
324 Записывает в bFragmented значение false
```

<a id="sym-1163110"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 327 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int32 Value)
```

AST · строки 327–331

```
329 Объявляет — UE::TScopeLock Lock(StoreLock);
330 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::I32, Value)
```

<a id="sym-1163111"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 333 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint32 Value)
```

AST · строки 333–337

```
335 Объявляет — UE::TScopeLock Lock(StoreLock);
336 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::U32, Value)
```

<a id="sym-1163112"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 339 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int64 Value)
```

AST · строки 339–343

```
341 Объявляет — UE::TScopeLock Lock(StoreLock);
342 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::I64, Value)
```

<a id="sym-1163113"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 345 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint64 Value)
```

AST · строки 345–349

```
347 Объявляет — UE::TScopeLock Lock(StoreLock);
348 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::U64, Value)
```

<a id="sym-1163114"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 351 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,float Value)
```

AST · строки 351–355

```
353 Объявляет — UE::TScopeLock Lock(StoreLock);
354 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Flt, Value)
```

<a id="sym-1163115"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 357 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,double Value)
```

AST · строки 357–361

```
359 Объявляет — UE::TScopeLock Lock(StoreLock);
360 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Dbl, Value)
```

<a id="sym-1163116"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 363 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,bool Value)
```

AST · строки 363–367

```
365 Объявляет — UE::TScopeLock Lock(StoreLock);
366 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Bool, Value)
```

<a id="sym-1163117"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 369 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FString & Value,uint32 CharCountCapacityHint)
```

AST · строки 369–373

```
371 Объявляет — UE::TScopeLock Lock(StoreLock);
372 Возвращает SetStringValueInternal(Key, Value, CharCountCapacityHint)
```

<a id="sym-1163118"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 375 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FDateTime & Value)
```

AST · строки 375–379

```
377 Объявляет — UE::TScopeLock Lock(StoreLock);
378 Возвращает SetDateTimeValueInternal(Key, Value)
```

<a id="sym-1163119"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 381 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int32 Value,const TFunction<bool (const int32 *,const int32 &)> & ConditionFn)
```

AST · строки 381–390

```
383 Объявляет — UE::TScopeLock Lock(StoreLock);
385 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](int32& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::I32, OutValue); }, [this, &Key](int32 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::I32, InValue); }, Value, ConditionFn)
```

<a id="sym-1163120"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0102

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 386 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0102(int32& OutValue)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this, &Key]
386 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::I32, OutValue)
```

<a id="sym-1163121"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0202

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 387 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0202(int32 InValue)
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — [this, &Key]
387 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::I32, InValue)
```

<a id="sym-1163122"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 392 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint32 Value,const TFunction<bool (const uint32 *,const uint32 &)> & ConditionFn)
```

AST · строки 392–401

```
394 Объявляет — UE::TScopeLock Lock(StoreLock);
396 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](uint32& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::U32, OutValue); }, [this, &Key](uint32 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::U32, InValue); }, Value, ConditionFn)
```

<a id="sym-1163123"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0302

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 397 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0302(uint32& OutValue)
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — [this, &Key]
397 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::U32, OutValue)
```

<a id="sym-1163124"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0402

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 398 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0402(uint32 InValue)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — [this, &Key]
398 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::U32, InValue)
```

<a id="sym-1163125"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 403 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int64 Value,const TFunction<bool (const int64 *,const int64 &)> & ConditionFn)
```

AST · строки 403–412

```
405 Объявляет — UE::TScopeLock Lock(StoreLock);
407 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](int64& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::I64, OutValue); }, [this, &Key](int64 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::I64, InValue); }, Value, ConditionFn)
```

<a id="sym-1163126"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0502

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 408 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0502(int64& OutValue)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — [this, &Key]
408 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::I64, OutValue)
```

<a id="sym-1163127"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0602

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 409 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0602(int64 InValue)
```

Лямбда AST · строки 409–409

```
409 Захват лямбды — [this, &Key]
409 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::I64, InValue)
```

<a id="sym-1163128"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 414 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint64 Value,const TFunction<bool (const uint64 *,const uint64 &)> & ConditionFn)
```

AST · строки 414–423

```
416 Объявляет — UE::TScopeLock Lock(StoreLock);
418 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](uint64& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::U64, OutValue); }, [this, &Key](uint64 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::U64, InValue); }, Value, ConditionFn)
```

<a id="sym-1163129"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0702

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 419 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0702(uint64& OutValue)
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — [this, &Key]
419 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::U64, OutValue)
```

<a id="sym-1163130"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0802

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 420 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0802(uint64 InValue)
```

Лямбда AST · строки 420–420

```
420 Захват лямбды — [this, &Key]
420 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::U64, InValue)
```

<a id="sym-1163131"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 425 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,float Value,const TFunction<bool (const float *,const float &)> & ConditionFn)
```

AST · строки 425–434

```
427 Объявляет — UE::TScopeLock Lock(StoreLock);
429 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](float& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::Flt, OutValue); }, [this, &Key](float InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::Flt, InValue); }, Value, ConditionFn)
```

<a id="sym-1163132"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0902

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 430 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0902(float& OutValue)
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — [this, &Key]
430 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Flt, OutValue)
```

<a id="sym-1163133"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0a02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 431 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0a02(float InValue)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [this, &Key]
431 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Flt, InValue)
```

<a id="sym-1163134"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 436 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,double Value,const TFunction<bool (const double *,const double &)> & ConditionFn)
```

AST · строки 436–445

```
438 Объявляет — UE::TScopeLock Lock(StoreLock);
440 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](double& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::Dbl, OutValue); }, [this, &Key](double InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::Dbl, InValue); }, Value, ConditionFn)
```

<a id="sym-1163135"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0b02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 441 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0b02(double& OutValue)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [this, &Key]
441 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Dbl, OutValue)
```

<a id="sym-1163136"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0c02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 442 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0c02(double InValue)
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [this, &Key]
442 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Dbl, InValue)
```

<a id="sym-1163137"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 447 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,bool Value,const TFunction<bool (const bool *,const bool &)> & ConditionFn)
```

AST · строки 447–456

```
449 Объявляет — UE::TScopeLock Lock(StoreLock);
451 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](bool& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::Bool, OutValue); }, [this, &Key](bool InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::Bool, InValue); }, Value, ConditionFn)
```

<a id="sym-1163138"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0d02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 452 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0d02(bool& OutValue)
```

Лямбда AST · строки 452–452

```
452 Захват лямбды — [this, &Key]
452 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Bool, OutValue)
```

<a id="sym-1163139"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0e02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 453 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0e02(bool InValue)
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [this, &Key]
453 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Bool, InValue)
```

<a id="sym-1163140"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 458 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FString & Value,const TFunction<bool (const FString *,const FString &)> & ConditionFn)
```

AST · строки 458–467

```
460 Объявляет — UE::TScopeLock Lock(StoreLock);
462 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](FString& OutValue) { return GetStringValueInternal(Key, OutValue); }, [this, &Key](const FString& InValue) { return SetStringValueInternal(Key, InValue); }, Value, ConditionFn)
```

<a id="sym-1163141"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b0f02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 463 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b0f02(FString& OutValue)
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — [this, &Key]
463 Возвращает GetStringValueInternal(Key, OutValue)
```

<a id="sym-1163142"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b1002

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 464 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b1002(const FString& InValue)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — [this, &Key]
464 Возвращает SetStringValueInternal(Key, InValue)
```

<a id="sym-1163143"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 469 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FDateTime & Value,const TFunction<bool (const FDateTime *,const FDateTime &)> & ConditionFn)
```

AST · строки 469–478

```
471 Объявляет — UE::TScopeLock Lock(StoreLock);
473 Возвращает AnalyticsPropertyStoreUtils::SetValue( [this, &Key](FDateTime& OutValue) { return GetDateTimeValueInternal(Key, OutValue); }, [this, &Key](const FDateTime& InValue) { return SetDateTimeValueInternal(Key, InValue); }, Value, ConditionFn)
```

<a id="sym-1163144"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b1102

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 474 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b1102(FDateTime& OutValue)
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — [this, &Key]
474 Возвращает GetDateTimeValueInternal(Key, OutValue)
```

<a id="sym-1163145"></a>

## FAnalyticsPropertyStore::Set::__anon44ea7a3b1202

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 475 · function

```
FAnalyticsPropertyStore::Set::__anon44ea7a3b1202(const FDateTime& InValue)
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [this, &Key]
475 Возвращает SetDateTimeValueInternal(Key, InValue)
```

<a id="sym-1163146"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 480 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (int32 &)> & UpdateFn)
```

AST · строки 480–488

```
482 Объявляет — UE::TScopeLock Lock(StoreLock);
484 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<int32>( [this, &Key](int32& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::I32, OutValue); }, [this, &Key](int32 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::I32, InValue); }, UpdateFn)
```

<a id="sym-1163147"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1302

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 485 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1302(int32& OutValue)
```

Лямбда AST · строки 485–485

```
485 Захват лямбды — [this, &Key]
485 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::I32, OutValue)
```

<a id="sym-1163148"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1402

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 486 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1402(int32 InValue)
```

Лямбда AST · строки 486–486

```
486 Захват лямбды — [this, &Key]
486 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::I32, InValue)
```

<a id="sym-1163149"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 490 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (uint32 &)> & UpdateFn)
```

AST · строки 490–498

```
492 Объявляет — UE::TScopeLock Lock(StoreLock);
494 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<uint32>( [this, &Key](uint32& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::U32, OutValue); }, [this, &Key](uint32 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::U32, InValue); }, UpdateFn)
```

<a id="sym-1163150"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1502

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 495 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1502(uint32& OutValue)
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — [this, &Key]
495 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::U32, OutValue)
```

<a id="sym-1163151"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1602

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 496 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1602(uint32 InValue)
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — [this, &Key]
496 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::U32, InValue)
```

<a id="sym-1163152"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 500 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (int64 &)> & UpdateFn)
```

AST · строки 500–508

```
502 Объявляет — UE::TScopeLock Lock(StoreLock);
504 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<int64>( [this, &Key](int64& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::I64, OutValue); }, [this, &Key](int64 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::I64, InValue); }, UpdateFn)
```

<a id="sym-1163153"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1702

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 505 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1702(int64& OutValue)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [this, &Key]
505 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::I64, OutValue)
```

<a id="sym-1163154"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1802

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 506 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1802(int64 InValue)
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — [this, &Key]
506 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::I64, InValue)
```

<a id="sym-1163155"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 510 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (uint64 &)> & UpdateFn)
```

AST · строки 510–518

```
512 Объявляет — UE::TScopeLock Lock(StoreLock);
514 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<uint64>( [this, &Key](uint64& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::U64, OutValue); }, [this, &Key](uint64 InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::U64, InValue); }, UpdateFn)
```

<a id="sym-1163156"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1902

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 515 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1902(uint64& OutValue)
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — [this, &Key]
515 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::U64, OutValue)
```

<a id="sym-1163157"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1a02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 516 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1a02(uint64 InValue)
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [this, &Key]
516 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::U64, InValue)
```

<a id="sym-1163158"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 520 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (float &)> & UpdateFn)
```

AST · строки 520–528

```
522 Объявляет — UE::TScopeLock Lock(StoreLock);
524 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<float>( [this, &Key](float& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::Flt, OutValue); }, [this, &Key](float InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::Flt, InValue); }, UpdateFn)
```

<a id="sym-1163159"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1b02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 525 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1b02(float& OutValue)
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [this, &Key]
525 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Flt, OutValue)
```

<a id="sym-1163160"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1c02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 526 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1c02(float InValue)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [this, &Key]
526 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Flt, InValue)
```

<a id="sym-1163161"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 530 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (double &)> & UpdateFn)
```

AST · строки 530–538

```
532 Объявляет — UE::TScopeLock Lock(StoreLock);
534 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<double>( [this, &Key](double& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::Dbl, OutValue); }, [this, &Key](double InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::Dbl, InValue); }, UpdateFn)
```

<a id="sym-1163162"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1d02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 535 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1d02(double& OutValue)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [this, &Key]
535 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Dbl, OutValue)
```

<a id="sym-1163163"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1e02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 536 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1e02(double InValue)
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [this, &Key]
536 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Dbl, InValue)
```

<a id="sym-1163164"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 540 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (bool &)> & UpdateFn)
```

AST · строки 540–548

```
542 Объявляет — UE::TScopeLock Lock(StoreLock);
544 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<bool>( [this, &Key](bool& OutValue) { return GetFixedSizeValueInternal(Key, ETypeCode::Bool, OutValue); }, [this, &Key](bool InValue) { return SetFixedSizeValueInternal(Key, ETypeCode::Bool, InValue); }, UpdateFn)
```

<a id="sym-1163165"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b1f02

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 545 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b1f02(bool& OutValue)
```

Лямбда AST · строки 545–545

```
545 Захват лямбды — [this, &Key]
545 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Bool, OutValue)
```

<a id="sym-1163166"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b2002

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 546 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b2002(bool InValue)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [this, &Key]
546 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Bool, InValue)
```

<a id="sym-1163167"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 550 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (FString &)> & UpdateFn)
```

AST · строки 550–558

```
552 Объявляет — UE::TScopeLock Lock(StoreLock);
554 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<FString>( [this, &Key](FString& OutValue) { return GetStringValueInternal(Key, OutValue); }, [this, &Key](const FString& InValue) { return SetStringValueInternal(Key, InValue); }, UpdateFn)
```

<a id="sym-1163168"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b2102

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 555 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b2102(FString& OutValue)
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — [this, &Key]
555 Возвращает GetStringValueInternal(Key, OutValue)
```

<a id="sym-1163169"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b2202

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 556 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b2202(const FString& InValue)
```

Лямбда AST · строки 556–556

```
556 Захват лямбды — [this, &Key]
556 Возвращает SetStringValueInternal(Key, InValue)
```

<a id="sym-1163170"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 560 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (FDateTime &)> & UpdateFn)
```

AST · строки 560–568

```
562 Объявляет — UE::TScopeLock Lock(StoreLock);
564 Возвращает AnalyticsPropertyStoreUtils::UpdateValue<FDateTime>( [this, &Key](FDateTime& OutValue) { return GetDateTimeValueInternal(Key, OutValue); }, [this, &Key](const FDateTime& InValue) { return SetDateTimeValueInternal(Key, InValue); }, UpdateFn)
```

<a id="sym-1163171"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b2302

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 565 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b2302(FDateTime& OutValue)
```

Лямбда AST · строки 565–565

```
565 Захват лямбды — [this, &Key]
565 Возвращает GetDateTimeValueInternal(Key, OutValue)
```

<a id="sym-1163172"></a>

## FAnalyticsPropertyStore::Update::__anon44ea7a3b2402

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 566 · function

```
FAnalyticsPropertyStore::Update::__anon44ea7a3b2402(const FDateTime& InValue)
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — [this, &Key]
566 Возвращает SetDateTimeValueInternal(Key, InValue)
```

<a id="sym-1163173"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 570 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,int32 & OutValue) const
```

AST · строки 570–574

```
572 Объявляет — UE::TScopeLock Lock(StoreLock);
573 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::I32, OutValue)
```

<a id="sym-1163174"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 576 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,uint32 & OutValue) const
```

AST · строки 576–580

```
578 Объявляет — UE::TScopeLock Lock(StoreLock);
579 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::U32, OutValue)
```

<a id="sym-1163175"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 582 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,int64 & OutValue) const
```

AST · строки 582–586

```
584 Объявляет — UE::TScopeLock Lock(StoreLock);
585 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::I64, OutValue)
```

<a id="sym-1163176"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 588 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,uint64 & OutValue) const
```

AST · строки 588–592

```
590 Объявляет — UE::TScopeLock Lock(StoreLock);
591 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::U64, OutValue)
```

<a id="sym-1163177"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 594 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,float & OutValue) const
```

AST · строки 594–598

```
596 Объявляет — UE::TScopeLock Lock(StoreLock);
597 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Flt, OutValue)
```

<a id="sym-1163178"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 600 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,double & OutValue) const
```

AST · строки 600–604

```
602 Объявляет — UE::TScopeLock Lock(StoreLock);
603 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Dbl, OutValue)
```

<a id="sym-1163179"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 606 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,bool & OutValue) const
```

AST · строки 606–610

```
608 Объявляет — UE::TScopeLock Lock(StoreLock);
609 Возвращает GetFixedSizeValueInternal(Key, ETypeCode::Bool, OutValue)
```

<a id="sym-1163180"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 612 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,FString & OutValue) const
```

AST · строки 612–616

```
614 Объявляет — UE::TScopeLock Lock(StoreLock);
615 Возвращает GetStringValueInternal(Key, OutValue)
```

<a id="sym-1163181"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 618 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,FDateTime & OutValue) const
```

AST · строки 618–622

```
620 Объявляет — UE::TScopeLock Lock(StoreLock);
621 Возвращает GetDateTimeValueInternal(Key, OutValue)
```

<a id="sym-1163182"></a>

## FAnalyticsPropertyStore::SetFixedSizeValueInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 624 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::SetFixedSizeValueInternal(const FString & Key,ETypeCode TypeCode,const uint8 * Value,uint32 Size)
```

AST · строки 624–661

```
626 Вызывает check(IsFixedSize(TypeCode))
629 Если (const uint32* RecordOffset = NameOffsetMap.Find(Key))
631   Объявляет — ETypeCode StoredValueType;
632   Вызывает StorageReader.Seek(*RecordOffset)
633   Вызывает StorageReader.Serialize(&StoredValueType, sizeof(ETypeCode))
634   Если (StoredValueType == TypeCode)
636     Вызывает StorageWriter.Seek(*RecordOffset + sizeof(TypeCode))
637     Вызывает StorageWriter.Serialize(const_cast<uint8*>(Value), Size)
638     Возвращает EStatusCode::Success
640   Возвращает EStatusCode::BadType
642 Иначе
645   Объявляет — int64 NewRecordOffset = StorageWriter.TotalSize();
646   Вызывает StorageWriter.Seek(NewRecordOffset)
649   Вызывает StorageWriter.Serialize(&TypeCode, sizeof(ETypeCode))
652   Вызывает StorageWriter.Serialize(const_cast<uint8*>(Value), Size)
655   Операция — StorageWriter << const_cast<FString&>(Key)
658   Вызывает NameOffsetMap.Emplace(Key, IntCastChecked<uint32>(NewRecordOffset))
659   Возвращает EStatusCode::Success
```

<a id="sym-1163183"></a>

## FAnalyticsPropertyStore::GetFixedSizeValueInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 663 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::GetFixedSizeValueInternal(const FString & Key,ETypeCode TypeCode,uint8 * OutValue,uint32 Size) const
```

AST · строки 663–681

```
665 Вызывает check(IsFixedSize(TypeCode))
668 Если (const uint32* RecordOffset = NameOffsetMap.Find(Key))
670   Объявляет — ETypeCode StoredTypeCode;
671   Вызывает StorageReader.Seek(*RecordOffset)
672   Вызывает StorageReader.Serialize(&StoredTypeCode, sizeof(ETypeCode))
673   Если (StoredTypeCode == TypeCode)
675     Вызывает StorageReader.Serialize(OutValue, Size)
676     Возвращает EStatusCode::Success
678   Возвращает EStatusCode::BadType
680 Возвращает EStatusCode::NotFound
```

<a id="sym-1163184"></a>

## FAnalyticsPropertyStore::SetStringValueInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 683 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::SetStringValueInternal(const FString & Key,const FString & Value,uint32 CharCountCapacityHint)
```

AST · строки 683–772

```
688 Объявляет — auto InsertFn = [this](const FString& Key, ETypeCode TypeCode, const void* Bytes, uint32 ByteCount, uint32 Capacity) { // Insert the new record at the end. int64 InsertOffset = StorageWriter.TotalSize(); StorageWriter.Seek(InsertOffset); // Write the value type. StorageWriter.Serialize(&TypeCode, sizeof(ETypeCode)); // Write the data size. StorageWriter.Serialize(const_cast<uint32*>(&ByteCount), sizeof(uint32)); // Write the capacity (in bytes) and reserve space if needed. StorageWriter.Serialize(&Capacity, sizeof(uint32)); // Write the data. StorageWriter.Serialize(const_cast<void*>(Bytes), ByteCount); // Reserve extra capacity if needed. if (Capacity > ByteCount) { StorageWriter.Seek(StorageWriter.TotalSize() + Capacity - ByteCount); // Reserve extra space for the value. } // Write the key. Let the FArchive encode the string. StorageWriter << const_cast<FString&>(Key); // Cache the offset to the newly inserted record. NameOffsetMap.Emplace(Key, IntCastChecked<uint32>(InsertOffset)); return EStatusCode::Success; };
721 Объявляет — FTCHARToUTF16 UTF16String(*Value, Value.Len() + 1);
722 Объявляет — const void* Data = UTF16String.Get();
723 Объявляет — uint32 DataSize = (UTF16String.Length() + 1) * sizeof(UTF16CHAR);
725 Если (const uint32* RecordOffset = NameOffsetMap.Find(Key))
728   Объявляет — ETypeCode StoredValueType;
729   Вызывает StorageReader.Seek(*RecordOffset)
730   Вызывает StorageReader.Serialize(&StoredValueType, sizeof(ETypeCode))
731   Если (StoredValueType == ETypeCode::Str)
734     Вызывает StorageReader.Seek(StorageReader.Tell() + sizeof(uint32))
737     Объявляет — uint32 AvailableCapacity;
738     Вызывает StorageReader.Serialize(&AvailableCapacity, sizeof(uint32))
741     Если (AvailableCapacity >= DataSize)
744       Вызывает StorageWriter.Seek(*RecordOffset + sizeof(ETypeCode))
745       Вызывает StorageWriter.Serialize(&DataSize, sizeof(uint32))
748       Вызывает StorageWriter.Seek(StorageWriter.Tell() + sizeof(uint32))
751       Вызывает StorageWriter.Serialize(const_cast<void*>(Data), DataSize)
752       Возвращает EStatusCode::Success
754     Иначе
757       Объявляет — ETypeCode Tombstone = ETypeCode::Str | ETypeCode::Dead;
758       Вызывает StorageWriter.Seek(*RecordOffset)
759       Вызывает StorageWriter.Serialize(&Tombstone, sizeof(ETypeCode))
760       Записывает в bFragmented значение true
763       Возвращает InsertFn(Key, ETypeCode::Str, Data, DataSize, DataSize)
766   Возвращает EStatusCode::BadType
769 Объявляет — constexpr uint32 MaxExtraCapacityReserved = 2 * 1024;
770 Объявляет — const uint32 RequestedCapacity = CharCountCapacityHint * static_cast<uint32>(sizeof(UTF16CHAR));
771 Возвращает InsertFn(Key, ETypeCode::Str, Data, DataSize, RequestedCapacity <= DataSize ? DataSize : FMath::Min(RequestedCapacity, DataSize + MaxExtraCapacityReserved))
```

<a id="sym-1163185"></a>

## FAnalyticsPropertyStore::SetStringValueInternal::__anon44ea7a3b2502

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 689 · function

```
FAnalyticsPropertyStore::SetStringValueInternal::__anon44ea7a3b2502(const FString& Key, ETypeCode TypeCode, const void* Bytes, uint32 ByteCount, uint32 Capacity)
```

Лямбда AST · строки 689–718

```
688 Захват лямбды — [this]
691 Объявляет — int64 InsertOffset = StorageWriter.TotalSize();
692 Вызывает StorageWriter.Seek(InsertOffset)
695 Вызывает StorageWriter.Serialize(&TypeCode, sizeof(ETypeCode))
698 Вызывает StorageWriter.Serialize(const_cast<uint32*>(&ByteCount), sizeof(uint32))
701 Вызывает StorageWriter.Serialize(&Capacity, sizeof(uint32))
704 Вызывает StorageWriter.Serialize(const_cast<void*>(Bytes), ByteCount)
707 Если (Capacity > ByteCount)
709   Вызывает StorageWriter.Seek(StorageWriter.TotalSize() + Capacity - ByteCount)
713 Операция — StorageWriter << const_cast<FString&>(Key)
716 Вызывает NameOffsetMap.Emplace(Key, IntCastChecked<uint32>(InsertOffset))
717 Возвращает EStatusCode::Success
```

<a id="sym-1163186"></a>

## FAnalyticsPropertyStore::GetStringValueInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 774 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::GetStringValueInternal(const FString & Key,FString & OutValue) const
```

AST · строки 774–806

```
778 Если (const uint32* RecordOffset = NameOffsetMap.Find(Key))
780   Объявляет — ETypeCode StoredTypeCode;
781   Вызывает StorageReader.Seek(*RecordOffset)
782   Вызывает StorageReader.Serialize(&StoredTypeCode, sizeof(ETypeCode))
783   Если (StoredTypeCode == ETypeCode::Str)
786     Объявляет — uint32 DataSize;
787     Вызывает StorageReader.Serialize(&DataSize, sizeof(uint32))
790     Вызывает StorageReader.Seek(StorageReader.Tell() + sizeof(uint32))
793     Объявляет — uint32 CharCountWithNull = DataSize / sizeof(UTF16CHAR);
794     Вызывает OutValue.GetCharArray().Empty(CharCountWithNull)
795     Вызывает OutValue.GetCharArray().AddUninitialized(CharCountWithNull)
796     Объявляет — auto Passthru = StringMemoryPassthru<UTF16CHAR>(OutValue.GetCharArray().GetData(), CharCountWithNull, CharCountWithNull);
797     Вызывает StorageReader.Serialize(Passthru.Get(), DataSize)
798     Записывает в Passthru.Get()[CharCountWithNull - 1] значение '\0'
799     Вызывает Passthru.Apply()
801     Возвращает EStatusCode::Success
803   Возвращает EStatusCode::BadType
805 Возвращает EStatusCode::NotFound
```

<a id="sym-1163187"></a>

## FAnalyticsPropertyStore::SetDateTimeValueInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 808 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::SetDateTimeValueInternal(const FString & Key,const FDateTime & Value)
```

AST · строки 808–812

```
810 Объявляет — int64 Ticks = Value.GetTicks();
811 Возвращает SetFixedSizeValueInternal(Key, ETypeCode::Date, reinterpret_cast<const uint8*>(&Ticks), sizeof(Ticks))
```

<a id="sym-1163188"></a>

## FAnalyticsPropertyStore::GetDateTimeValueInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 814 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::GetDateTimeValueInternal(const FString & Key,FDateTime & OutValue) const
```

AST · строки 814–823

```
816 Объявляет — int64 Ticks;
817 Объявляет — EStatusCode Status = GetFixedSizeValueInternal(Key, ETypeCode::Date, Ticks);
818 Если (Status == EStatusCode::Success)
820   Записывает в OutValue значение FDateTime(Ticks)
822 Возвращает Status
```

<a id="sym-1163189"></a>

## FAnalyticsPropertyStore::Defragment

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 825 · function

```
void FAnalyticsPropertyStore::Defragment()
```

Выполняет присваивание bFragmented из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 825–829

```
828 Записывает в bFragmented значение false
```

<a id="sym-1163190"></a>

## FAnalyticsPropertyStore::VisitAll

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 831 · function

```
void FAnalyticsPropertyStore::VisitAll(const TFunction<void (FAnalyticsEventAttribute &&)> & VisitFn) const
```

AST · строки 831–918

```
833 Объявляет — UE::TScopeLock Lock(StoreLock);
835 Перебор — for (const TPair<FString, uint32>& NameOffsetPair : NameOffsetMap)
837   Объявляет — ETypeCode TypeCode;
838   Вызывает StorageReader.Seek(NameOffsetPair.Value)
839   Операция — StorageReader << TypeCode
840   Выбор ветви — switch (RawType(TypeCode))
842     Ветка ETypeCode::I32
844       Объявляет — int32 V;
845       Вызывает StorageReader.Serialize(&V, sizeof(V))
846       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
847       Выходит из ближайшего цикла или switch — break;
850     Ветка ETypeCode::U32
852       Объявляет — uint32 V;
853       Вызывает StorageReader.Serialize(&V, sizeof(V))
854       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
855       Выходит из ближайшего цикла или switch — break;
858     Ветка ETypeCode::I64
860       Объявляет — int64 V;
861       Вызывает StorageReader.Serialize(&V, sizeof(V))
862       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
863       Выходит из ближайшего цикла или switch — break;
866     Ветка ETypeCode::U64
868       Объявляет — uint64 V;
869       Вызывает StorageReader.Serialize(&V, sizeof(V))
870       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
871       Выходит из ближайшего цикла или switch — break;
874     Ветка ETypeCode::Flt
876       Объявляет — float V;
877       Вызывает StorageReader.Serialize(&V, sizeof(V))
878       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
879       Выходит из ближайшего цикла или switch — break;
882     Ветка ETypeCode::Dbl
884       Объявляет — double V;
885       Вызывает StorageReader.Serialize(&V, sizeof(V))
886       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
887       Выходит из ближайшего цикла или switch — break;
890     Ветка ETypeCode::Bool
892       Объявляет — bool V;
893       Вызывает StorageReader.Serialize(&V, sizeof(V))
894       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
895       Выходит из ближайшего цикла или switch — break;
898     Ветка ETypeCode::Str
900       Объявляет — FString V;
901       Вызывает GetStringValueInternal(NameOffsetPair.Key, V)
902       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V))
903       Выходит из ближайшего цикла или switch — break;
906     Ветка ETypeCode::Date
908       Объявляет — FDateTime V;
909       Вызывает GetDateTimeValueInternal(NameOffsetPair.Key, V)
910       Вызывает VisitFn(FAnalyticsEventAttribute(NameOffsetPair.Key, V.ToIso8601()))
911       Выходит из ближайшего цикла или switch — break;
914     Ветка default
915       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1163191"></a>

## FAnalyticsPropertyStore::Flush

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 920 · function

```
bool FAnalyticsPropertyStore::Flush(bool bAsync,const FTimespan & Timeout)
```

AST с фрагментами · строки 920–1022

```
922 Если (!IsValid())
924   Возвращает false
929 Если (AutoRTFM::IsClosed())
932   Если (Timeout < FTimespan::MaxValue())
934     Возвращает false
938   Вызывает AutoRTFM::PushOnCommitHandler(this, [this, bAsync] { Flush(bAsync, FTimespan::MaxValue()); })
942   Возвращает true
945 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsPropertyStore::Flush)
948 Объявляет — auto FlushLockedFn = [this, bAsync](bool bNoWaiting) { // Ensure the previous task completed. Only one thread at a time can write the file. if (FlushTask.IsValid()) { // If the task completed or can be successfully canceled. if (FlushTask->IsDone() || FlushTask->Cancel()) { FlushTask.Reset(); } else if (bNoWaiting) { return false; // Not allowed to wait. Don't flush. } else { // Wait for task to complete. FlushTask->EnsureCompletion(); FlushTask.Reset(); } } if (bAsync) { // Copy the storage buffer in a reusable buffer since there is at most one async flush at any point in time. This prevent allocating, // buffer sizes match most of the time. AsyncFlushDataCopy = StorageBuf; FlushTask = MakeUnique<FAsyncTask<FFlushWorker>>(*this); if (FlushTask) { FlushTask->StartBackgroundTask(); return true; // Task started. } } // Flush synchronously. FlushInternal(StorageBuf); return true; // Flushed. };
989 Если (Timeout.IsZero())
991   Если (!StoreLock.TryLock())
993     Возвращает false
995   Операция — ON_SCOPE_EXIT{ StoreLock.Unlock(); }
996   Возвращает FlushLockedFn(/*bNoWaiting*/true)
1000 Если (Timeout == FTimespan::MaxValue())
1002   Объявляет — UE::TScopeLock ScopeLock(StoreLock);
1003   Возвращает FlushLockedFn(/*bNoWaiting*/false)
1007 Объявляет — double StartTimeSecs = FPlatformTime::Seconds();
1008 Тело цикла — do
1010   Если (StoreLock.TryLock())
1012     Операция — ON_SCOPE_EXIT { StoreLock.Unlock(); }
1013     Если (FlushLockedFn(/*bNoWaiting*/true))
1015       Возвращает true
1018   Вызывает FPlatformProcess::Sleep(FloatCastChecked<float>(FTimespan::FromMilliseconds(1).GetTotalSeconds(), 1./1000.))
1008 Условие продолжения — (FPlatformTime::Seconds() - StartTimeSecs < Timeout.GetTotalSeconds())
1021 Возвращает false
```

<a id="sym-1163192"></a>

## FAnalyticsPropertyStore::Flush::__anon44ea7a3b2602

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 939 · function

```
FAnalyticsPropertyStore::Flush::__anon44ea7a3b2602
```

Лямбда AST · строки 939–941

```
938 Захват лямбды — [this, bAsync]
940 Вызывает Flush(bAsync, FTimespan::MaxValue())
```

<a id="sym-1163193"></a>

## FAnalyticsPropertyStore::Flush::__anon44ea7a3b2702

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 949 · function

```
FAnalyticsPropertyStore::Flush::__anon44ea7a3b2702(bool bNoWaiting)
```

Лямбда AST · строки 949–986

```
948 Захват лямбды — [this, bAsync]
951 Если (FlushTask.IsValid())
954   Если (FlushTask->IsDone() || FlushTask->Cancel())
956     Вызывает FlushTask.Reset()
958   Иначе
958     Если (bNoWaiting)
960       Возвращает false
962     Иначе
965       Вызывает FlushTask->EnsureCompletion()
966       Вызывает FlushTask.Reset()
970 Если (bAsync)
974   Записывает в AsyncFlushDataCopy значение StorageBuf
975   Записывает в FlushTask значение MakeUnique<FAsyncTask<FFlushWorker>>(*this)
976   Если (FlushTask)
978     Вызывает FlushTask->StartBackgroundTask()
979     Возвращает true
984 Вызывает FlushInternal(StorageBuf)
985 Возвращает true
```

<a id="sym-1163194"></a>

## FAnalyticsPropertyStore::FlushInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 1024 · function

```
void FAnalyticsPropertyStore::FlushInternal(const TArray<uint8> & Data)
```

AST · строки 1024–1044

```
1026 Объявляет — AnalyticsPropertyStoreUtils::FAnalyticsStoreFileHeader Header;
1027 Записывает в Header.Version значение AnalyticsPropertyStoreUtils::StoreFormatVersion
1028 Записывает в Header.DataSize значение Data.Num()
1031 Объявляет — FMD5 Md5;
1032 Вызывает Md5.Update(Data.GetData(), Data.Num())
1033 Вызывает Md5.Final(Header.Checksum)
1036 Вызывает FileHandle->Seek(0)
1037 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&Header), sizeof(Header))
1040 Вызывает FileHandle->Write(Data.GetData(), Data.Num())
1043 Вызывает FileHandle->Flush()
```

<a id="sym-1163195"></a>

## FAnalyticsPropertyStore::FFlushWorker::FFlushWorker

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 1046 · function

```
FAnalyticsPropertyStore::FFlushWorker::FFlushWorker(FAnalyticsPropertyStore & InStore)
```

Границы Ctags · строки 1046–1049

```
1048 Пустое тело функции.
```

<a id="sym-1163196"></a>

## FAnalyticsPropertyStore::FFlushWorker::DoWork

Source/Runtime/Analytics/Analytics/Private/AnalyticsPropertyStore.cpp, строка 1051 · function

```
void FAnalyticsPropertyStore::FFlushWorker::DoWork()
```

Передаёт управление Store.FlushInternal с аргументами Store.AsyncFlushDataCopy. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1051–1055

```
1054 Вызывает Store.FlushInternal(Store.AsyncFlushDataCopy)
```

<a id="sym-1163197"></a>

## AggregateAttributes

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 8 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void AggregateAttributes(TArray<FAnalyticsEventAttribute> & AggregatedAttibutes,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 8–33

```
11 Перебор — for (const FAnalyticsEventAttribute& Attribute : Attributes)
13   Объявляет — bool AttributeWasFound = false;
15   Перебор — for (FAnalyticsEventAttribute& AggregatedAttribute : AggregatedAttibutes)
17     Если (Attribute.GetName() == AggregatedAttribute.GetName())
19       Обновляет AggregatedAttribute операцией += с Attribute
22       Записывает в AttributeWasFound значение true
23       Выходит из ближайшего цикла или switch — break;
27   Если (AttributeWasFound == false)
30     Вызывает AggregatedAttibutes.Add(Attribute)
```

<a id="sym-1163198"></a>

## FAnalyticsSpan::SetProvider

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 35 · function

```
void FAnalyticsSpan::SetProvider(TSharedPtr<IAnalyticsProvider> Provider)
```

Выполняет присваивание AnalyticsProvider из Provider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в AnalyticsProvider значение Provider
```

<a id="sym-1163199"></a>

## FAnalyticsSpan::SetStackDepth

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 40 · function

```
void FAnalyticsSpan::SetStackDepth(uint32 Depth)
```

Выполняет присваивание StackDepth из Depth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в StackDepth значение Depth
```

<a id="sym-1163200"></a>

## FAnalyticsSpan::GetElapsedTime

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 45 · function

```
double FAnalyticsSpan::GetElapsedTime()
```

AST · строки 45–48

```
47 Возвращает (FDateTime::UtcNow() - StartTime).GetTotalSeconds()
```

<a id="sym-1163201"></a>

## FAnalyticsSpan::GetDuration

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 50 · function

```
double FAnalyticsSpan::GetDuration() const
```

AST · строки 50–53

```
52 Возвращает Duration
```

<a id="sym-1163202"></a>

## FAnalyticsSpan::Start

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 55 · function

```
void FAnalyticsSpan::Start(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 55–68

```
58 Записывает в Guid значение FGuid::NewGuid()
59 Записывает в Attributes значение AdditionalAttributes
60 Записывает в ThreadId значение FPlatformTLS::GetCurrentThreadId()
61 Записывает в StartTime значение FDateTime::UtcNow()
62 Записывает в EndTime значение FDateTime::UtcNow()
63 Записывает в Duration значение 0
64 Записывает в IsActive значение true
67 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Span_GUID"), Guid.ToString()))
```

<a id="sym-1163203"></a>

## FAnalyticsSpan::GetIsActive

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 70 · function

```
bool FAnalyticsSpan::GetIsActive() const
```

AST · строки 70–73

```
72 Возвращает IsActive
```

<a id="sym-1163204"></a>

## FAnalyticsSpan::End

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 75 · function

```
void FAnalyticsSpan::End(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 75–109

```
78 Если (IsActive == false)
80   Завершает вызов без значения
84 Записывает в EndTime значение FDateTime::UtcNow()
85 Записывает в Duration значение (EndTime - StartTime).GetTotalSeconds()
88 Вызывает AddAttributes(AdditionalAttributes)
90 Объявляет — const uint32 SpanSchemaVersion = 2;
91 Объявляет — const FString SpanEventName = "Span";
93 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
95 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SchemaVersion"), SpanSchemaVersion))
96 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Span_Name"), Name.ToString()))
97 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Span_ThreadId"), ThreadId))
98 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Span_Depth"), StackDepth))
99 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Span_StartUTC"), StartTime.ToUnixTimestampDecimal()))
100 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Span_EndUTC"), EndTime.ToUnixTimestampDecimal()))
101 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Span_TimeInSec"), Duration))
103 Если (AnalyticsProvider.IsValid())
105   Вызывает AnalyticsProvider->RecordEvent(SpanEventName, EventAttributes)
108 Записывает в IsActive значение false
```

<a id="sym-1163205"></a>

## FAnalyticsSpan::AddAttributes

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 111 · function

```
void FAnalyticsSpan::AddAttributes(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

Передаёт управление AggregateAttributes с аргументами Attributes, AdditionalAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает AggregateAttributes(Attributes, AdditionalAttributes)
```

<a id="sym-1163206"></a>

## FAnalyticsSpan::RecordEvent

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 116 · function

```
void FAnalyticsSpan::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 116–124

```
118 Если (AnalyticsProvider.IsValid())
120   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
121   Вызывает AggregateAttributes(EventAttributes, AdditionalAttributes)
122   Вызывает AnalyticsProvider->RecordEvent(EventName, EventAttributes)
```

<a id="sym-1163207"></a>

## FAnalyticsSpan::GetName

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 126 · function

```
const FName & FAnalyticsSpan::GetName() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Name
```

<a id="sym-1163208"></a>

## FAnalyticsSpan::GetId

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 131 · function

```
FGuid FAnalyticsSpan::GetId() const
```

AST · строки 131–134

```
133 Возвращает Guid
```

<a id="sym-1163209"></a>

## FAnalyticsSpan::GetAttributes

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 136 · function

```
const TArray<FAnalyticsEventAttribute> & FAnalyticsSpan::GetAttributes() const
```

Границы Ctags · строки 136–139

```
138 Возвращает Attributes
```

<a id="sym-1163210"></a>

## FAnalyticsSpan::GetStackDepth

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 141 · function

```
uint32 FAnalyticsSpan::GetStackDepth() const
```

AST · строки 141–144

```
143 Возвращает StackDepth
```

<a id="sym-1163211"></a>

## FAnalyticsTracer::SetProvider

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 146 · function

```
void FAnalyticsTracer::SetProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

Выполняет присваивание AnalyticsProvider из InProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в AnalyticsProvider значение InProvider
```

<a id="sym-1163212"></a>

## FAnalyticsTracer::GetCurrentSpan

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 151 · function

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetCurrentSpan() const
```

AST · строки 151–154

```
153 Возвращает ActiveSpanStack.Num() ? ActiveSpanStack.Top() : TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1163213"></a>

## FAnalyticsTracer::StartSession

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 156 · function

```
void FAnalyticsTracer::StartSession()
```

AST · строки 156–159

```
158 Записывает в SessionSpan значение StartSpan(TEXT("Session"), TSharedPtr<IAnalyticsSpan>())
```

<a id="sym-1163214"></a>

## FAnalyticsTracer::EndSession

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 161 · function

```
void FAnalyticsTracer::EndSession()
```

AST · строки 161–177

```
163 Объявляет — FScopeLock ScopeLock(&CriticalSection);
165 Вызывает EndSpan(SessionSpan)
166 Вызывает SessionSpan.Reset()
169 Цикл с условием — while (ActiveSpanStack.Num())
171   Вызывает EndSpan(ActiveSpanStack[0])
174 Вызывает ActiveSpanStack.Reset()
176 Вызывает AnalyticsProvider.Reset()
```

<a id="sym-1163215"></a>

## FAnalyticsTracer::StartSpan

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 179 · function

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::StartSpan(const FName NewSpanName,TSharedPtr<IAnalyticsSpan> ParentSpan,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 179–201

```
181 Объявляет — FScopeLock ScopeLock(&CriticalSection);
182 Объявляет — TSharedPtr<IAnalyticsSpan> NewSpan = MakeShared<FAnalyticsSpan>(NewSpanName);
185 Если (ParentSpan.IsValid())
187   Если (SpanHeirarchy.Find(ParentSpan->GetId()))
190     Вызывает SpanHeirarchy[ParentSpan->GetId()].Emplace(NewSpan)
192   Иначе
195     Вызывает SpanHeirarchy.Emplace(ParentSpan->GetId(), { NewSpan })
200 Возвращает StartSpanInternal(NewSpan, AdditionalAttributes) ? NewSpan : TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1163216"></a>

## FAnalyticsTracer::BeginRegion

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 203 · function

```
void FAnalyticsTracer::BeginRegion(TSharedPtr<IAnalyticsSpan> Span)
```

AST · строки 203–221

```
206 Объявляет — FName RegionName = Span->GetName();
208 Объявляет — uint32 NameCounter = 0;
210 Цикл с условием — while (RegionNames.Find(RegionName) != nullptr)
213   Объявляет — FNameBuilder NameBuilder(Span->GetName());
214   Записывает в RegionName значение FName(FName(*FString::Printf(TEXT("%s%d"), *Span->GetName().ToString(), ++NameCounter)))
218 Вызывает RegionNames.Emplace(RegionName, Span->GetId())
220 Вызывает TRACE_BEGIN_REGION(*RegionName.ToString())
```

<a id="sym-1163217"></a>

## FAnalyticsTracer::EndRegion

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 223 · function

```
void FAnalyticsTracer::EndRegion(TSharedPtr<IAnalyticsSpan> Span)
```

AST · строки 223–237

```
226 Цикл — for (TMap<FName, FGuid>::TConstIterator it(RegionNames); it; ++it)
229   Если ((*it).Value == Span->GetId())
231     Объявляет — const FName& RegionName = (*it).Key;
232     Вызывает TRACE_END_REGION(*RegionName.ToString())
233     Вызывает RegionNames.Remove(RegionName)
234     Завершает вызов без значения
```

<a id="sym-1163218"></a>

## FAnalyticsTracer::StartSpanInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 239 · function

```
bool FAnalyticsTracer::StartSpanInternal(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 239–252

```
241 Объявляет — TSharedPtr<IAnalyticsSpan> LastAdddedActiveSpan = ActiveSpanStack.Num() ? ActiveSpanStack.Top() : TSharedPtr<IAnalyticsSpan>();
242 Вызывает Span->SetStackDepth(LastAdddedActiveSpan.IsValid() ? LastAdddedActiveSpan->GetStackDepth() + 1 : 0)
243 Вызывает Span->SetProvider(AnalyticsProvider)
244 Вызывает Span->Start(AdditionalAttributes)
246 Вызывает BeginRegion(Span)
249 Вызывает ActiveSpanStack.Emplace(Span)
251 Возвращает true
```

<a id="sym-1163219"></a>

## FAnalyticsTracer::EndSpan

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 254 · function

```
bool FAnalyticsTracer::EndSpan(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 254–258

```
256 Объявляет — FScopeLock ScopeLock(&CriticalSection);
257 Возвращает EndSpanInternal(Span, AdditionalAttributes)
```

<a id="sym-1163220"></a>

## FAnalyticsTracer::EndSpanInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 260 · function

```
bool FAnalyticsTracer::EndSpanInternal(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 260–287

```
262 Если (Span.IsValid())
264   Вызывает Span->End(AdditionalAttributes)
266   Вызывает EndRegion(Span)
268   Вызывает ActiveSpanStack.Remove(Span)
271   Объявляет — const TArray<TWeakPtr<IAnalyticsSpan>>* ChildSpans = SpanHeirarchy.Find(Span->GetId());
273   Если (ChildSpans != nullptr)
275     Перебор — for (TWeakPtr<IAnalyticsSpan> ChildSpanWeakPtr : *ChildSpans)
278       Вызывает EndSpanInternal(ChildSpanWeakPtr.Pin(), Span->GetAttributes())
283   Вызывает SpanHeirarchy.Remove(Span->GetId())
286 Возвращает false
```

<a id="sym-1163221"></a>

## FAnalyticsTracer::GetSessionSpan

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 289 · function

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetSessionSpan() const
```

AST · строки 289–292

```
291 Возвращает SessionSpan
```

<a id="sym-1163222"></a>

## FAnalyticsTracer::GetSpanInternal

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 294 · function

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetSpanInternal(const FName Name)
```

AST · строки 294–307

```
296 Цикл — for (int32 i = 0; i < ActiveSpanStack.Num(); ++i)
298   Объявляет — TSharedPtr<IAnalyticsSpan> Span = ActiveSpanStack[i];
300   Если (Span.IsValid() && Span->GetName() == Name)
302     Возвращает Span
306 Возвращает TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1163223"></a>

## FAnalyticsTracer::GetSpan

Source/Runtime/Analytics/Analytics/Private/AnalyticsTracer.cpp, строка 309 · function

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetSpan(const FName Name)
```

AST · строки 309–313

```
311 Объявляет — FScopeLock ScopeLock(&CriticalSection);
312 Возвращает GetSpanInternal(Name)
```

<a id="sym-1163224"></a>

## LexToString

Source/Runtime/Analytics/Analytics/Private/Interfaces/IAnalyticsProvider.cpp, строка 5 · function

```
const TCHAR * LexToString(EAnalyticsRecordEventMode Mode)
```

AST · строки 5–16

```
7 Выбор ветви — switch (Mode)
9   Ветка EAnalyticsRecordEventMode::Cached
9     Возвращает TEXT("Cached")
10   Ветка EAnalyticsRecordEventMode::Immediate
10     Возвращает TEXT("Immediate")
12   Ветка default
13     Вызывает checkf(false, TEXT("Please, implement new modes here"))
14     Возвращает TEXT("Unknown")
```

<a id="sym-1163225"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnalyticsPropertyStoreAutomationTest,"System.Analytics.PropertyStore",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::MediumPriority)bool FAnalyticsPropertyStoreAutomationTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 16–402

```
18 Объявляет — static const FString I32Key = "MyInt32";
19 Объявляет — static const FString U32Key = "MyUInt32";
20 Объявляет — static const FString I64Key = "MyIint64";
21 Объявляет — static const FString U64Key = "MyUint64";
22 Объявляет — static const FString FltKey = "MyFloat";
23 Объявляет — static const FString DblKey = "MyDouble";
24 Объявляет — static const FString BoolKey = "MyBool";
25 Объявляет — static const FString Str1Key = "MyStr1";
26 Объявляет — static const FString Str2Key = "MyStr2";
27 Объявляет — static const FString DateKey = "MyDate";
29 Объявляет — int32 Expected_I32 = 10;
30 Объявляет — uint32 Expected_U32 = 20;
31 Объявляет — int64 Expected_I64 = 30;
32 Объявляет — uint64 Expected_U64 = 40;
33 Объявляет — float Expected_Flt = 50.0f;
34 Объявляет — double Expected_Dbl = 60.0;
35 Объявляет — bool Expected_Bool = true;
36 Объявляет — FString Expected_Str1 = "Hello World";
37 Объявляет — FString Expected_Str2 = "Just Do It";
38 Объявляет — FDateTime Expected_Date = FDateTime::UtcNow();
43 Ветка препроцессора — #if DO_CHECK
44   Объявляет — int32 Actual_I32;
45   Объявляет — uint32 Actual_U32;
46   Объявляет — int64 Actual_I64;
47   Объявляет — uint64 Acutal_U64;
48   Объявляет — float Actual_Flt;
49   Объявляет — double Actual_Dbl;
50   Объявляет — bool Actual_Bool;
51   Объявляет — FString Actual_Str1;
52   Объявляет — FString Actual_Str2;
53   Объявляет — FDateTime Actual_Date;
54   Объявляет — int32 NotFoundDummy;
58 Вызывает IFileManager::Get().MakeDirectory(*FPaths::AutomationTransientDir(), /*Tree*/true)
59 Объявляет — FString TestStorePathname = FPaths::AutomationTransientDir() / TEXT("AnalyticsPropertyStoreTest.bin");
63 Объявляет — FAnalyticsPropertyStore Store;
64 Вызывает check(!Store.IsValid())
65 Вызывает check(Store.Num() == 0)
70 Объявляет — FAnalyticsPropertyStore Store;
71 Вызывает verify(Store.Create(TestStorePathname, /*CapacityHint*/2 * 1024))
72 Вызывает check(Store.IsValid())
73 Вызывает check(Store.Num() == 0)
74 Вызывает Store.Flush()
75 Вызывает verify(Store.Load(TestStorePathname))
76 Вызывает check(Store.IsValid())
77 Вызывает check(Store.Num() == 0)
82 Объявляет — FAnalyticsPropertyStore Store;
83 Вызывает verify(Store.Create(TestStorePathname, /*CapacityHint*/2 * 1024))
84 Вызывает check(Store.IsValid())
85 Вызывает check(Store.Num() == 0)
88 Вызывает verify(Store.Set(I32Key, Expected_I32) == IAnalyticsPropertyStore::EStatusCode::Success)
89 Вызывает verify(Store.Set(U32Key, Expected_U32) == IAnalyticsPropertyStore::EStatusCode::Success)
90 Вызывает verify(Store.Set(I64Key, Expected_I64) == IAnalyticsPropertyStore::EStatusCode::Success)
91 Вызывает verify(Store.Set(U64Key, Expected_U64) == IAnalyticsPropertyStore::EStatusCode::Success)
92 Вызывает verify(Store.Set(FltKey, Expected_Flt) == IAnalyticsPropertyStore::EStatusCode::Success)
93 Вызывает verify(Store.Set(DblKey, Expected_Dbl) == IAnalyticsPropertyStore::EStatusCode::Success)
94 Вызывает verify(Store.Set(BoolKey, Expected_Bool) == IAnalyticsPropertyStore::EStatusCode::Success)
95 Вызывает verify(Store.Set(Str1Key, Expected_Str1, /*CapacityInChars*/25) == IAnalyticsPropertyStore::EStatusCode::Success)
96 Вызывает verify(Store.Set(DateKey, Expected_Date) == IAnalyticsPropertyStore::EStatusCode::Success)
97 Вызывает verify(Store.Set(Str2Key, Expected_Str2) == IAnalyticsPropertyStore::EStatusCode::Success)
100 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I32 == Actual_I32)
101 Вызывает check(Store.Get(U32Key, Actual_U32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_U32 == Actual_U32)
102 Вызывает check(Store.Get(I64Key, Actual_I64) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I64 == Actual_I64)
103 Вызывает check(Store.Get(U64Key, Acutal_U64) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_U64 == Acutal_U64)
104 Вызывает check(Store.Get(FltKey, Actual_Flt) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Flt == Actual_Flt)
105 Вызывает check(Store.Get(DblKey, Actual_Dbl) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Dbl == Actual_Dbl)
106 Вызывает check(Store.Get(BoolKey, Actual_Bool) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Bool == Actual_Bool)
107 Вызывает check(Store.Get(Str1Key, Actual_Str1) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Str1 == Actual_Str1)
108 Вызывает check(Store.Get(DateKey, Actual_Date) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Date == Actual_Date)
109 Вызывает check(Store.Get(Str2Key, Actual_Str2) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Str2 == Actual_Str2)
112 Вызывает check(Store.Get(TEXT("ShouldNotFound"), NotFoundDummy) == IAnalyticsPropertyStore::EStatusCode::NotFound)
115 Вызывает check(Store.Get(I32Key, Actual_U32) == IAnalyticsPropertyStore::EStatusCode::BadType && Actual_U32 == Expected_U32)
116 Вызывает check(Store.Get(Str2Key, Actual_Dbl) == IAnalyticsPropertyStore::EStatusCode::BadType && Actual_Dbl == Expected_Dbl)
119 Вызывает check(Store.Contains(I32Key))
120 Вызывает check(Store.Contains(U32Key))
121 Вызывает check(Store.Contains(I64Key))
122 Вызывает check(Store.Contains(U64Key))
123 Вызывает check(Store.Contains(FltKey))
124 Вызывает check(Store.Contains(DblKey))
125 Вызывает check(Store.Contains(BoolKey))
126 Вызывает check(Store.Contains(Str1Key))
127 Вызывает check(Store.Contains(DateKey))
128 Вызывает check(Store.Contains(Str2Key))
129 Вызывает check(!Store.Contains(TEXT("IDoNotExist")))
132 Записывает в Expected_I32 значение 2000
133 Вызывает verify(Store.Set(I32Key, Expected_I32) == IAnalyticsPropertyStore::EStatusCode::Success)
134 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success)
135 Вызывает check(Expected_I32 == Actual_I32)
138 Записывает в Expected_Str1 значение TEXT("Hello World Update")
139 Вызывает verify(Store.Set(Str1Key, Expected_Str1) == IAnalyticsPropertyStore::EStatusCode::Success)
140 Вызывает check(Store.Get(Str1Key, Actual_Str1) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_Str1 == Expected_Str1)
141 Вызывает check(Store.Get(Str2Key, Actual_Str2) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Str2 == Actual_Str2)
144 Записывает в Expected_Str2 значение TEXT("Hello World Extend")
145 Вызывает verify(Store.Set(Str2Key, Expected_Str2) == IAnalyticsPropertyStore::EStatusCode::Success)
146 Вызывает check(Store.Get(Str2Key, Actual_Str2) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Str2 == Actual_Str2)
149 Операция — ++Expected_I32
150 Вызывает verify(Store.Set(I32Key, Expected_I32, [](const int32* Actual, const int32& Proposed) { return *Actual < Proposed; }) == IAnalyticsPropertyStore::EStatusCode::Success)
151 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I32 == Actual_I32)
154 Вызывает verify(Store.Set(FltKey, Expected_Flt - 50.0f, [](const float* Actual, const float& Proposed) { return *Actual < Proposed; }) == IAnalyticsPropertyStore::EStatusCode::Declined)
155 Вызывает check(Store.Get(FltKey, Actual_Flt) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_Flt == Expected_Flt)
158 Вызывает verify(Store.Set(BoolKey, Expected_Dbl, [](const double* Actual, const double& Proposed) { check(false); return *Actual < Proposed; }) == IAnalyticsPropertyStore::EStatusCode::BadType)
161 Записывает в Expected_Str1 значение TEXT("Hi, this is Joe, how are you?")
162 Вызывает verify(Store.Set(Str1Key, Expected_Str1, [&](const FString* Actual, const FString& Proposed) { check(*Actual == Actual_Str1); check(Proposed == Expected_Str1); return true; }) == IAnalyticsPropertyStore::EStatusCode::Success)
163 Вызывает check(Store.Get(Str1Key, Actual_Str1) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_Str1 == Expected_Str1)
166 Операция — ++Expected_I64
167 Вызывает verify(Store.Update(I64Key, [](int64& InOutStored) { ++InOutStored; return true; }) == IAnalyticsPropertyStore::EStatusCode::Success)
168 Вызывает check(Store.Get(I64Key, Actual_I64) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_I64 == Expected_I64)
171 Вызывает verify(Store.Update(DateKey, [](FDateTime& InOutStored) { InOutStored = FDateTime::UtcNow(); return false; }) == IAnalyticsPropertyStore::EStatusCode::Declined)
172 Вызывает check(Store.Get(DateKey, Actual_Date) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_Date == Expected_Date)
175 Вызывает verify(Store.Update(Str1Key, [](uint32& InOutStored) { check(false); return true; }) == IAnalyticsPropertyStore::EStatusCode::BadType)
178 Записывает в Expected_Bool значение !Expected_Bool
179 Вызывает verify(Store.Update(BoolKey, [&](bool& InOutStored) { check(InOutStored == Actual_Bool); InOutStored = Expected_Bool; return true; }) == IAnalyticsPropertyStore::EStatusCode::Success)
180 Вызывает check(Store.Get(BoolKey, Actual_Bool) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_Bool == Expected_Bool)
183 Вызывает Store.VisitAll([&](FAnalyticsEventAttribute&& Attr) { if (Attr.GetName() == I32Key) { check(Attr.GetValue() == LexToString(Expected_I32)); } else if (Attr.GetName() == U32Key) { check(Attr.GetValue() == LexToString(Expected_U32)); } else if (Attr.GetName() == I64Key) { check(Attr.GetValue() == LexToString(Expected_I64)); } else if (Attr.GetName() == U64Key) { check(Attr.GetValue() == LexToString(Expected_U64)); } else if (Attr.GetName() == FltKey) { check(Attr.GetValue() == FString::SanitizeFloat(Expected_Flt)); } else if (Attr.GetName() == DblKey) { check(Attr.GetValue() == FString::SanitizeFloat(Expected_Dbl)); } else if (Attr.GetName() == BoolKey) { check(Attr.GetValue() == LexToString(Expected_Bool)); } else if (Attr.GetName() == Str1Key) { check(Attr.GetValue() == Expected_Str1); } else if (Attr.GetName() == DateKey) { check(Attr.GetValue() == Expected_Date.ToIso8601()); } else if (Attr.GetName() == Str2Key) { check(Attr.GetValue() == Expected_Str2); } else { check(false); // This is an unexpected key... } })
232 Вызывает Store.Flush()
237 Объявляет — FAnalyticsPropertyStore Store;
238 Вызывает verify(Store.Load(TestStorePathname))
239 Вызывает check(Store.IsValid())
240 Вызывает check(Store.Num() == 10)
242 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I32 == Actual_I32)
243 Вызывает check(Store.Get(U32Key, Actual_U32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_U32 == Actual_U32)
244 Вызывает check(Store.Get(I64Key, Actual_I64) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I64 == Actual_I64)
245 Вызывает check(Store.Get(U64Key, Acutal_U64) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_U64 == Acutal_U64)
246 Вызывает check(Store.Get(FltKey, Actual_Flt) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Flt == Actual_Flt)
247 Вызывает check(Store.Get(DblKey, Actual_Dbl) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Dbl == Actual_Dbl)
248 Вызывает check(Store.Get(BoolKey, Actual_Bool) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Bool == Actual_Bool)
249 Вызывает check(Store.Get(Str1Key, Actual_Str1) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Str1 == Actual_Str1)
250 Вызывает check(Store.Get(DateKey, Actual_Date) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Date == Actual_Date)
251 Вызывает check(Store.Get(Str2Key, Actual_Str2) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_Str2 == Actual_Str2)
254 Вызывает verify(Store.Remove(U32Key))
255 Вызывает verify(Store.Remove(I32Key))
256 Вызывает verify(Store.Remove(Str1Key))
257 Вызывает verify(Store.Remove(I64Key))
258 Вызывает verify(!Store.Remove(I64Key))
259 Вызывает verify(Store.Remove(U64Key))
260 Вызывает verify(Store.Remove(DblKey))
261 Вызывает verify(Store.Remove(FltKey))
262 Вызывает verify(Store.Remove(BoolKey))
263 Вызывает verify(Store.Remove(Str2Key))
264 Вызывает verify(!Store.Remove(Str2Key))
265 Вызывает verify(Store.Remove(DateKey))
266 Вызывает verify(!Store.Remove(TEXT("IDoNotExist")))
268 Вызывает check(Store.Num() == 0)
271 Вызывает check(!Store.Contains(I32Key))
272 Вызывает check(!Store.Contains(U32Key))
273 Вызывает check(!Store.Contains(I64Key))
274 Вызывает check(!Store.Contains(U64Key))
275 Вызывает check(!Store.Contains(FltKey))
276 Вызывает check(!Store.Contains(DblKey))
277 Вызывает check(!Store.Contains(BoolKey))
278 Вызывает check(!Store.Contains(Str1Key))
279 Вызывает check(!Store.Contains(DateKey))
280 Вызывает check(!Store.Contains(Str2Key))
283 Вызывает Store.Flush()
288 Объявляет — FAnalyticsPropertyStore Store;
289 Вызывает verify(Store.Load(TestStorePathname))
290 Вызывает check(Store.Num() == 0)
292 Вызывает check(!Store.Contains(I32Key))
293 Вызывает check(!Store.Contains(U32Key))
294 Вызывает check(!Store.Contains(I64Key))
295 Вызывает check(!Store.Contains(U64Key))
296 Вызывает check(!Store.Contains(FltKey))
297 Вызывает check(!Store.Contains(DblKey))
298 Вызывает check(!Store.Contains(BoolKey))
299 Вызывает check(!Store.Contains(Str1Key))
300 Вызывает check(!Store.Contains(DateKey))
301 Вызывает check(!Store.Contains(Str2Key))
304 Вызывает verify(Store.Set(I64Key, Expected_I64, [](const int64* Actual, const int64& Proposed) { return Actual == nullptr; }) == IAnalyticsPropertyStore::EStatusCode::Success)
305 Вызывает check(Store.Get(I64Key, Actual_I64) == IAnalyticsPropertyStore::EStatusCode::Success && Actual_I64 == Expected_I64)
308 Вызывает verify(Store.Set(I32Key, Expected_I32, [](const int32* Actual, const int32& Proposed) { return Actual != nullptr; }) == IAnalyticsPropertyStore::EStatusCode::Declined)
309 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::NotFound && Actual_I32 == Expected_I32)
311 Вызывает check(Store.Num() == 1)
313 Вызывает verify(Store.Set(Str2Key, Expected_Str2) == IAnalyticsPropertyStore::EStatusCode::Success)
314 Вызывает verify(Store.Set(DblKey, Expected_Dbl) == IAnalyticsPropertyStore::EStatusCode::Success)
315 Вызывает verify(Store.Set(BoolKey, Expected_Bool) == IAnalyticsPropertyStore::EStatusCode::Success)
318 Вызывает Store.RemoveAll()
319 Вызывает check(Store.Num() == 0)
320 Вызывает check(!Store.Contains(I64Key))
321 Вызывает check(!Store.Contains(DblKey))
322 Вызывает check(!Store.Contains(Str2Key))
323 Вызывает check(!Store.Contains(BoolKey))
328 Объявляет — TUniquePtr<FAnalyticsPropertyStore> Store = MakeUnique<FAnalyticsPropertyStore>();
329 Вызывает verify(Store->Create(TestStorePathname, /*CapacityHint*/2 * 1024))
331 Вызывает Store->Set(I32Key, Expected_I32)
332 Вызывает Store->Set(U32Key, Expected_U32)
333 Вызывает Store->Set(I64Key, Expected_I64)
334 Вызывает Store->Set(U64Key, Expected_U64)
335 Вызывает Store->Set(FltKey, Expected_Flt)
336 Вызывает Store->Set(DblKey, Expected_Dbl)
337 Вызывает Store->Set(BoolKey, Expected_Bool)
338 Вызывает Store->Set(Str1Key, Expected_Str1, /*CapacityInChars*/25)
339 Вызывает Store->Set(DateKey, Expected_Date)
340 Вызывает Store->Set(Str2Key, Expected_Str2)
341 Вызывает Store->Flush()
342 Вызывает Store.Reset()
344 Объявляет — TUniquePtr<IFileHandle> FileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*TestStorePathname, /*bAppend*/true, /*bAllowRead*/true));
345 Вызывает FileHandle->Seek(55)
346 Объявляет — uint32 Corruption[] = { 66, 99, 1, 7, 44, 8888 };
347 Вызывает FileHandle->Write(reinterpret_cast<uint8*>(Corruption), sizeof(Corruption))
348 Вызывает FileHandle.Reset()
350 Записывает в Store значение MakeUnique<FAnalyticsPropertyStore>()
351 Вызывает verify(!Store->Load(TestStorePathname))
357 Объявляет — FAnalyticsPropertyStore Store;
358 Вызывает verify(Store.Create(TestStorePathname, /*CapacityHint*/2 * 1024))
359 Вызывает Store.Set(I32Key, Expected_I32)
360 Вызывает Store.Flush()
363 Вызывает verify(Store.Load(TestStorePathname))
364 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I32 == Actual_I32)
367 Вызывает verify(Store.Create(TestStorePathname, /*CapacityHint*/2 * 1024))
368 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::NotFound)
369 Вызывает check(!Store.Contains(I32Key))
375 Объявляет — FAnalyticsPropertyStore Store;
376 Вызывает verify(Store.Create(TestStorePathname, /*CapacityHint*/2 * 1024))
377 Вызывает Store.Set(I32Key, Expected_I32)
378 Вызывает Store.Flush(/*bAsync*/true)
381 Вызывает verify(Store.Load(TestStorePathname))
382 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I32 == Actual_I32)
388 Объявляет — FAnalyticsPropertyStore Store;
389 Вызывает verify(Store.Create(TestStorePathname, /*CapacityHint*/2 * 1024))
390 Вызывает Store.Set(I32Key, Expected_I32)
391 Вызывает Store.Flush(/*bAsync*/true, FTimespan::FromMilliseconds(100))
394 Вызывает verify(Store.Load(TestStorePathname))
395 Вызывает check(Store.Get(I32Key, Actual_I32) == IAnalyticsPropertyStore::EStatusCode::Success && Expected_I32 == Actual_I32)
399 Вызывает IFileManager::Get().Delete(*TestStorePathname)
401 Возвращает true
```

<a id="sym-1163226"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00102

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 150 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00102(const int32* Actual, const int32& Proposed)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает *Actual < Proposed
```

<a id="sym-1163227"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00202

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 154 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00202(const float* Actual, const float& Proposed)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает *Actual < Proposed
```

<a id="sym-1163228"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00302

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 158 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00302(const double* Actual, const double& Proposed)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Вызывает check(false)
158 Возвращает *Actual < Proposed
```

<a id="sym-1163229"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00402

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 162 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00402(const FString* Actual, const FString& Proposed)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [&]
162 Вызывает check(*Actual == Actual_Str1)
162 Вызывает check(Proposed == Expected_Str1)
162 Возвращает true
```

<a id="sym-1163230"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00502

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 167 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00502(int64& InOutStored)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — []
167 Операция — ++InOutStored
167 Возвращает true
```

<a id="sym-1163231"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00602

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 171 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00602(FDateTime& InOutStored)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Записывает в InOutStored значение FDateTime::UtcNow()
171 Возвращает false
```

<a id="sym-1163232"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00702

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 175 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00702(uint32& InOutStored)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Вызывает check(false)
175 Возвращает true
```

<a id="sym-1163233"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00802

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 179 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00802(bool& InOutStored)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&]
179 Вызывает check(InOutStored == Actual_Bool)
179 Записывает в InOutStored значение Expected_Bool
179 Возвращает true
```

<a id="sym-1163234"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00902

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 184 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00902(FAnalyticsEventAttribute&& Attr)
```

Лямбда AST · строки 184–229

```
183 Захват лямбды — [&]
185 Если (Attr.GetName() == I32Key)
187   Вызывает check(Attr.GetValue() == LexToString(Expected_I32))
189 Иначе
189   Если (Attr.GetName() == U32Key)
191     Вызывает check(Attr.GetValue() == LexToString(Expected_U32))
193   Иначе
193     Если (Attr.GetName() == I64Key)
195       Вызывает check(Attr.GetValue() == LexToString(Expected_I64))
197     Иначе
197       Если (Attr.GetName() == U64Key)
199         Вызывает check(Attr.GetValue() == LexToString(Expected_U64))
201       Иначе
201         Если (Attr.GetName() == FltKey)
203           Вызывает check(Attr.GetValue() == FString::SanitizeFloat(Expected_Flt))
205         Иначе
205           Если (Attr.GetName() == DblKey)
207             Вызывает check(Attr.GetValue() == FString::SanitizeFloat(Expected_Dbl))
209           Иначе
209             Если (Attr.GetName() == BoolKey)
211               Вызывает check(Attr.GetValue() == LexToString(Expected_Bool))
213             Иначе
213               Если (Attr.GetName() == Str1Key)
215                 Вызывает check(Attr.GetValue() == Expected_Str1)
217               Иначе
217                 Если (Attr.GetName() == DateKey)
219                   Вызывает check(Attr.GetValue() == Expected_Date.ToIso8601())
221                 Иначе
221                   Если (Attr.GetName() == Str2Key)
223                     Вызывает check(Attr.GetValue() == Expected_Str2)
225                   Иначе
227                     Вызывает check(false)
```

<a id="sym-1163235"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00a02

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 304 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00a02(const int64* Actual, const int64& Proposed)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — []
304 Возвращает Actual == nullptr
```

<a id="sym-1163236"></a>

## FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00b02

Source/Runtime/Analytics/Analytics/Private/Tests/AnalyticsPropertyStoreTests.cpp, строка 308 · function

```
FAnalyticsPropertyStoreAutomationTest::RunTest::__anon4786f6b00b02(const int32* Actual, const int32& Proposed)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — []
308 Возвращает Actual != nullptr
```

<a id="sym-1163237"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnalytics,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1163238"></a>

## FAnalytics::FAnalytics

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 43 · prototype

```
FAnalytics::FAnalytics()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163089)

<a id="sym-1163239"></a>

## FAnalytics::~FAnalytics

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 44 · prototype

```
FAnalytics::~FAnalytics()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163090)

<a id="sym-1163240"></a>

## FAnalytics::Get

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 52 · function

```
FAnalytics & FAnalytics::Get()
```

Границы Ctags · строки 52–55

```
54 Возвращает FModuleManager::LoadModuleChecked< FAnalytics >( "Analytics" )
```

<a id="sym-1163241"></a>

## FAnalytics::IsAvailable

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 62 · function

```
bool FAnalytics::IsAvailable()
```

AST · строки 62–65

```
64 Возвращает FModuleManager::Get().IsModuleLoaded( "Analytics" )
```

<a id="sym-1163242"></a>

## FAnalytics::CreateAnalyticsProvider

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 77 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalytics::CreateAnalyticsProvider(const FName & ProviderModuleName,const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163091)

Комментарий исходника

```
Factory function to create a specific analytics provider by providing the string name of the provider module, which will be dynamically loaded.
@param ProviderModuleName	The name of the module that contains the specific provider. It must be the primary module interface.
@param GetConfigvalue	Delegate used to configure the provider. The provider will call this delegate once for each key it requires for configuration.
@returns		the analytics provider instance that was created. Could be NULL if initialization failed.
```

<a id="sym-1163243"></a>

## FAnalytics::CreateAnalyticsTracer

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 79 · prototype

```
TSharedPtr<IAnalyticsTracer> FAnalytics::CreateAnalyticsTracer()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163092)

<a id="sym-1163244"></a>

## FAnalytics::GetDefaultConfiguredProvider

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 86 · function

```
TSharedPtr<IAnalyticsProvider> FAnalytics::GetDefaultConfiguredProvider()
```

AST · строки 86–94

```
88 Объявляет — FAnalytics::ConfigFromIni AnalyticsConfig;
89 Возвращает FAnalytics::Get().CreateAnalyticsProvider( // call the factory function FAnalytics::ConfigFromIni::GetDefaultProviderModuleName(), // use the default config to find the provider name FAnalyticsProviderConfigurationDelegate::CreateRaw( // bind to the delegate using default INI sections &AnalyticsConfig, // use default INI config sections &FAnalytics::ConfigFromIni::GetValue))
```

<a id="sym-1163245"></a>

## FAnalytics::ConfigFromIni::ConfigFromIni

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 116 · function

```
FAnalytics::ConfigFromIni::ConfigFromIni()
```

AST · строки 116–120

```
117 Инициализирует — :IniName(GEngineIni)
119 Вызывает SetSectionNameByBuildType(GetAnalyticsBuildType())
```

<a id="sym-1163246"></a>

## FAnalytics::ConfigFromIni::ConfigFromIni

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 123 · function

```
FAnalytics::ConfigFromIni::ConfigFromIni(EAnalyticsBuildType InBuildType)
```

AST · строки 123–127

```
124 Инициализирует — :IniName(GEngineIni)
126 Вызывает SetSectionNameByBuildType(InBuildType)
```

<a id="sym-1163247"></a>

## FAnalytics::ConfigFromIni::ConfigFromIni

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 130 · function

```
FAnalytics::ConfigFromIni::ConfigFromIni(const FString & InIniName,const FString & InSectionName)
```

AST · строки 130–134

```
131 Инициализирует — :IniName(InIniName) ,SectionName(InSectionName)
133 Пустое тело функции.
```

<a id="sym-1163248"></a>

## FAnalytics::ConfigFromIni::ConfigFromIni

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 137 · function

```
FAnalytics::ConfigFromIni::ConfigFromIni(const FString & InIniName,const FString & SectionNameDevelopment,const FString & SectionNameDebug,const FString & SectionNameTest,const FString & SectionNameRelease)
```

AST · строки 137–148

```
138 Инициализирует — :IniName(InIniName)
140 Объявляет — EAnalyticsBuildType BuildType = GetAnalyticsBuildType();
141 Записывает в SectionName значение BuildType == EAnalyticsBuildType::Release ? SectionNameRelease : BuildType == EAnalyticsBuildType::Debug ? SectionNameDebug : BuildType == EAnalyticsBuildType::Test ? SectionNameTest : SectionNameDevelopment
```

<a id="sym-1163249"></a>

## FAnalytics::ConfigFromIni::GetValue

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 151 · function

```
FString FAnalytics::ConfigFromIni::GetValue(const FString & KeyName,bool bIsRequired) const
```

AST · строки 151–154

```
153 Возвращает FAnalytics::Get().GetConfigValueFromIni(IniName, SectionName, KeyName, bIsRequired)
```

<a id="sym-1163250"></a>

## FAnalytics::ConfigFromIni::GetDefaultProviderModuleName

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 162 · function

```
FName FAnalytics::ConfigFromIni::GetDefaultProviderModuleName()
```

AST · строки 162–167

```
164 Объявляет — FString ProviderModuleName;
165 Вызывает GConfig->GetString(TEXT("Analytics"), TEXT("ProviderModuleName"), ProviderModuleName, GEngineIni)
166 Возвращает FName(*ProviderModuleName)
```

<a id="sym-1163251"></a>

## FAnalytics::ConfigFromIni::SetSectionNameByBuildType

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 170 · function

```
void FAnalytics::ConfigFromIni::SetSectionNameByBuildType(EAnalyticsBuildType InBuildType)
```

AST · строки 170–179

```
172 Записывает в SectionName значение InBuildType == EAnalyticsBuildType::Release ? TEXT("Analytics") : InBuildType == EAnalyticsBuildType::Debug ? TEXT("AnalyticsDebug") : InBuildType == EAnalyticsBuildType::Test ? TEXT("AnalyticsTest") : TEXT("AnalyticsDevelopment")
```

<a id="sym-1163252"></a>

## FAnalytics::GetConfigValueFromIni

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 191 · prototype

```
FString FAnalytics::GetConfigValueFromIni(const FString & IniName,const FString & SectionName,const FString & KeyName,bool bIsRequired)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163093)

Комментарий исходника

```
Helper for reading configuration values from an INI file (which will be a common scenario). 
This is exposed here so we're not exporting more classes from the module. It's merely a helper for ConfigFromIni struct above.
```

<a id="sym-1163253"></a>

## FAnalytics::WriteConfigValueToIni

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 196 · prototype

```
void FAnalytics::WriteConfigValueToIni(const FString & IniName,const FString & SectionName,const FString & KeyName,const FString & Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163094)

Комментарий исходника

```
Helper for writing configuration values from to an INI file (which will be a common scenario).
```

<a id="sym-1163254"></a>

## FAnalytics::StartupModule

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 199 · prototype

```
void FAnalytics::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163095)

<a id="sym-1163255"></a>

## FAnalytics::ShutdownModule

Source/Runtime/Analytics/Analytics/Public/Analytics.h, строка 200 · prototype

```
void FAnalytics::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163096)

<a id="sym-1163256"></a>

## GetAnalyticsBuildType

Source/Runtime/Analytics/Analytics/Public/AnalyticsBuildType.h, строка 32 · prototype

```
EAnalyticsBuildType GetAnalyticsBuildType()
```

Комментарий исходника

```
Get the analytics build type. Generally used to determine the keys to use to configure an analytics provider.
```

<a id="sym-1163257"></a>

## AnalyticsBuildTypeToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsBuildType.h, строка 35 · prototype

```
const TCHAR * AnalyticsBuildTypeToString(EAnalyticsBuildType Type)
```

Комментарий исходника

```
Convert an EAnalyticsBuildType to string.
```

<a id="sym-1163258"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 11 · function

```
decltype(auto) AnalyticsConversionToString(const T & Value)
```

Возвращает результат LexToString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LexToString(Value)
```

<a id="sym-1163259"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 16 · function

```
FString AnalyticsConversionToString(FString && Value)
```

Возвращает результат MoveTemp с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MoveTemp(Value)
```

<a id="sym-1163260"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 20 · function

```
FString AnalyticsConversionToString(const FString & Value)
```

AST · строки 20–23

```
22 Возвращает Value
```

<a id="sym-1163261"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 25 · function

```
FString AnalyticsConversionToString(FStringView Value)
```

Возвращает результат FString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FString(Value)
```

<a id="sym-1163262"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 32 · function

```
FString AnalyticsConversionToString(float Value)
```

AST · строки 32–50

```
34 Если (FPlatformMath::IsFinite(Value))
36   Если (Value > ANALYTICS_MAX_FLOAT_VALUE_BEFORE_EXPONENTIAL_NOTATION || Value < -ANALYTICS_MAX_FLOAT_VALUE_BEFORE_EXPONENTIAL_NOTATION)
38     Возвращает FString::Printf(TEXT("%.9e"), Value)
40   Иначе
42     Возвращает LexToSanitizedString(Value)
45 Иначе
48   Возвращает "null"
```

<a id="sym-1163263"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 51 · function

```
FString AnalyticsConversionToString(double Value)
```

AST · строки 51–69

```
53 Если (FPlatformMath::IsFinite(Value))
55   Если (Value > ANALYTICS_MAX_FLOAT_VALUE_BEFORE_EXPONENTIAL_NOTATION || Value < -ANALYTICS_MAX_FLOAT_VALUE_BEFORE_EXPONENTIAL_NOTATION)
57     Возвращает FString::Printf(TEXT("%.9e"), Value)
59   Иначе
61     Возвращает LexToSanitizedString(Value)
64 Иначе
67   Возвращает "null"
```

<a id="sym-1163264"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 73 · function

```
FString AnalyticsConversionToString(const TArray<T,AllocatorType> & ValueArray)
```

AST · строки 73–85

```
75 Объявляет — FString Result;
77 Перебор — for (const T& Value : ValueArray)
79   Обновляет Result операцией += с AnalyticsConversionToString(Value)
80   Обновляет Result операцией += с TEXT(",")
83 Вызывает Result.LeftChopInline(1, EAllowShrinking::No)
84 Возвращает Result
```

<a id="sym-1163265"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 89 · function

```
FString AnalyticsConversionToString(const TArrayView<T> & ValueArray)
```

AST · строки 89–101

```
91 Объявляет — FString Result;
93 Перебор — for (const T& Value : ValueArray)
95   Обновляет Result операцией += с AnalyticsConversionToString(Value)
96   Обновляет Result операцией += с TEXT(",")
99 Вызывает Result.LeftChopInline(1, EAllowShrinking::No)
100 Возвращает Result
```

<a id="sym-1163266"></a>

## AnalyticsConversionToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 105 · function

```
FString AnalyticsConversionToString(const TMap<KeyType,ValueType,Allocator,KeyFuncs> & ValueMap)
```

AST · строки 105–119

```
107 Объявляет — FString Result;
109 Перебор — for (auto& KVP : ValueMap)
111   Обновляет Result операцией += с AnalyticsConversionToString(KVP.Key)
112   Обновляет Result операцией += с TEXT(":")
113   Обновляет Result операцией += с AnalyticsConversionToString(KVP.Value)
114   Обновляет Result операцией += с TEXT(",")
117 Вызывает Result.LeftChopInline(1, EAllowShrinking::No)
118 Возвращает Result
```

<a id="sym-1163267"></a>

## AnalyticsConversion::ToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsConversion.h, строка 125 · function

```
decltype(auto) AnalyticsConversion::ToString(T && Value)
```

AST · строки 125–128

```
127 Возвращает AnalyticsConversionToString(Forward<T>(Value))
```

<a id="sym-1163268"></a>

## LexToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 12 · function

```
const TCHAR * LexToString(FJsonNull)
```

Возвращает результат TEXT с аргументами "null". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TEXT("null")
```

<a id="sym-1163269"></a>

## FJsonFragment::FJsonFragment

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 22 · function

```
FJsonFragment::FJsonFragment(FString && StringRef)
```

AST · строки 22–22

```
22 Инициализирует — : FragmentString(MoveTemp(StringRef))
22 Пустое тело функции.
```

<a id="sym-1163270"></a>

## LexToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 26 · function

```
const TCHAR * LexToString(const FJsonFragment & Fragment)
```

AST · строки 26–31

```
28 Если (Fragment.FragmentString.IsEmpty())
29   Возвращает LexToString(FJsonNull{})
30 Возвращает *Fragment.FragmentString
```

<a id="sym-1163271"></a>

## LexToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 33 · function

```
FString LexToString(FJsonFragment && Fragment)
```

AST · строки 33–38

```
35 Если (Fragment.FragmentString.IsEmpty())
36   Возвращает LexToString(FJsonNull{})
37 Возвращает MoveTemp(Fragment.FragmentString)
```

<a id="sym-1163272"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 71 · prototype

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute(FString InName,ValueType && InValue)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163293)

<a id="sym-1163273"></a>

## FAnalyticsEventAttribute::GetName

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 73 · prototype

```
const FString & FAnalyticsEventAttribute::GetName() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163299)

<a id="sym-1163274"></a>

## FAnalyticsEventAttribute::GetValue

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 74 · prototype

```
const FString & FAnalyticsEventAttribute::GetValue() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163300)

<a id="sym-1163275"></a>

## FAnalyticsEventAttribute::IsJsonFragment

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 75 · prototype

```
bool FAnalyticsEventAttribute::IsJsonFragment() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163301)

<a id="sym-1163276"></a>

## FAnalyticsEventAttribute::SetValue

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 79 · prototype

```
void FAnalyticsEventAttribute::SetValue(ValueType && InValue)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163302)

Комментарий исходника

```
Allow setting value for any type that supports LexToString
```

<a id="sym-1163277"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 82 · prototype

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163289)

Комментарий исходника

```
Default ctor since we declare a custom ctor.
```

<a id="sym-1163278"></a>

## FAnalyticsEventAttribute::~FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 83 · prototype

```
FAnalyticsEventAttribute::~FAnalyticsEventAttribute()
```

Реализация для этой записи пока не установлена.

<a id="sym-1163279"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 86 · prototype

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute(const FAnalyticsEventAttribute & RHS)
```

Комментарий исходника

```
Reinstate the default copy ctor because that one still works fine.
```

<a id="sym-1163280"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 89 · prototype

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute(FAnalyticsEventAttribute && RHS)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163292)

Комментарий исходника

```
Hack to allow copy ctor using an rvalue-ref. This class only "sort of" acts like an immutable class because the const members prevents assignment, which was not intended when this code was changed.
```

<a id="sym-1163281"></a>

## FAnalyticsEventAttribute::operator =

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 92 · prototype

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator =(const FAnalyticsEventAttribute & RHS)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163294)

Комментарий исходника

```
Hack to allow assignment. This class only "sort of" acts like an immutable class because the const members prevents assignment, which was not intended when this code was changed.
```

<a id="sym-1163282"></a>

## FAnalyticsEventAttribute::operator =

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 95 · prototype

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator =(FAnalyticsEventAttribute && RHS)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163297)

Комментарий исходника

```
Hack to allow assignment. This class only "sort of" acts like an immutable class because the const members prevents assignment, which was not intended when this code was changed.
```

<a id="sym-1163283"></a>

## FAnalyticsEventAttribute::operator +=

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 98 · prototype

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator +=(const FAnalyticsEventAttribute & RHS)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163295)

Комментарий исходника

```
ALlow aggregation of attributes
```

<a id="sym-1163284"></a>

## FAnalyticsEventAttribute::operator +

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 101 · prototype

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator +(const FAnalyticsEventAttribute & RHS)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163296)

Комментарий исходника

```
ALlow aggregation of attributes
```

<a id="sym-1163285"></a>

## FAnalyticsEventAttribute::ToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 105 · prototype

```
FString FAnalyticsEventAttribute::ToString() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163298)

Комментарий исходника

```
If you need the old AttrValue behavior (i.e. stringify everything), call this function instead.
```

<a id="sym-1163286"></a>

## FAnalyticsEventAttribute::SwitchToJsonFragment

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 109 · prototype

```
void FAnalyticsEventAttribute::SwitchToJsonFragment()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163303)

Комментарий исходника

```
Legacy support for old RecordEventJson API. Don't call this directly.
```

<a id="sym-1163287"></a>

## FAnalyticsEventAttribute::IsValidAttributeName

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 111 · function

```
bool FAnalyticsEventAttribute::IsValidAttributeName(const FString & InName)
```

AST · строки 111–114

```
113 Возвращает !InName.IsEmpty() && InName != TEXT("EventName") && InName != TEXT("DateOffset")
```

<a id="sym-1163288"></a>

## FAnalyticsEventAttribute::CheckName

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 117 · function

```
FString & FAnalyticsEventAttribute::CheckName(FString & InName)
```

Границы Ctags · строки 117–122

```
120 Вызывает check(IsValidAttributeName(InName))
121 Возвращает InName
```

<a id="sym-1163289"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 131 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnalyticsEventAttribute::FAnalyticsEventAttribute()
```

AST · строки 131–139

```
132 Инициализирует — : AttrName() , AttrValueString() , AttrValueNumber(0) , AttrValueBool(false) , AttrType(AttrTypeEnum::String)
137 Пустое тело функции.
```

<a id="sym-1163290"></a>

## FAnalyticsEventAttribute::~FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 141 · prototype

```
FAnalyticsEventAttribute::~FAnalyticsEventAttribute()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163291"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 143 · prototype

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute(const FAnalyticsEventAttribute & RHS)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163292"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 145 · function

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute(FAnalyticsEventAttribute && RHS)
```

AST · строки 145–153

```
145 Инициализирует — : AttrName(MoveTemp(const_cast<FString&>(RHS.AttrName))) , AttrValueString(MoveTemp(const_cast<FString&>(RHS.AttrValueString))) // no need to use MoveTemp on intrinsic types. , AttrValueNumber(RHS.AttrValueNumber) , AttrValueBool(RHS.AttrValueBool) , AttrType(RHS.AttrType)
151 Пустое тело функции.
```

<a id="sym-1163293"></a>

## FAnalyticsEventAttribute::FAnalyticsEventAttribute

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 156 · function

```
FAnalyticsEventAttribute::FAnalyticsEventAttribute(FString InName,ValueType && InValue)
```

AST · строки 156–164

```
157 Инициализирует — : AttrName(MoveTemp(CheckName(InName))) , AttrValueString(AnalyticsConversionToString(Forward<ValueType>(InValue))) , AttrValueNumber(0) , AttrValueBool(false) , AttrType(TIsArithmetic<typename TDecay<ValueType>::Type>::Value || std::is_same_v<typename TDecay<ValueType>::Type, FJsonNull> || std::is_same_v<typename TDecay<ValueType>::Type, FJsonFragment> ? AttrTypeEnum::JsonFragment : AttrTypeEnum::String)
162 Пустое тело функции.
```

<a id="sym-1163294"></a>

## FAnalyticsEventAttribute::operator =

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 167 · function

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator =(const FAnalyticsEventAttribute & RHS)
```

Границы Ctags · строки 167–180

```
169 Если (&RHS == this)
171   Возвращает *this
174 Записывает в const_cast<FString&>(AttrName) значение RHS.AttrName
175 Записывает в const_cast<FString&>(AttrValueString) значение RHS.AttrValueString
176 Записывает в const_cast<double&>(AttrValueNumber) значение RHS.AttrValueNumber
177 Записывает в const_cast<bool&>(AttrValueBool) значение RHS.AttrValueBool
178 Записывает в const_cast<AttrTypeEnum&>(AttrType) значение RHS.AttrType
179 Возвращает *this
```

<a id="sym-1163295"></a>

## FAnalyticsEventAttribute::operator +=

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 182 · function

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator +=(const FAnalyticsEventAttribute & RHS)
```

Границы Ctags · строки 182–185

```
184 Возвращает *this+RHS
```

<a id="sym-1163296"></a>

## FAnalyticsEventAttribute::operator +

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 187 · function

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator +(const FAnalyticsEventAttribute & RHS)
```

Границы Ctags · строки 187–196

```
189 Если (&RHS == this)
191   Возвращает *this
194 Обновляет const_cast<double&>(AttrValueNumber) операцией += с RHS.AttrValueNumber
195 Возвращает *this
```

<a id="sym-1163297"></a>

## FAnalyticsEventAttribute::operator =

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 198 · function

```
FAnalyticsEventAttribute & FAnalyticsEventAttribute::operator =(FAnalyticsEventAttribute && RHS)
```

Границы Ctags · строки 198–212

```
200 Если (&RHS == this)
202   Возвращает *this
205 Записывает в const_cast<FString&>(AttrName) значение MoveTemp(const_cast<FString&>(RHS.AttrName))
206 Записывает в const_cast<FString&>(AttrValueString) значение MoveTemp(const_cast<FString&>(RHS.AttrValueString))
208 Записывает в const_cast<double&>(AttrValueNumber) значение RHS.AttrValueNumber
209 Записывает в const_cast<bool&>(AttrValueBool) значение RHS.AttrValueBool
210 Записывает в const_cast<AttrTypeEnum&>(AttrType) значение RHS.AttrType
211 Возвращает *this
```

<a id="sym-1163298"></a>

## FAnalyticsEventAttribute::ToString

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 214 · function

```
FString FAnalyticsEventAttribute::ToString() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает GetValue()
```

<a id="sym-1163299"></a>

## FAnalyticsEventAttribute::GetName

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 219 · function

```
const FString & FAnalyticsEventAttribute::GetName() const
```

Границы Ctags · строки 219–222

```
221 Возвращает AttrName
```

<a id="sym-1163300"></a>

## FAnalyticsEventAttribute::GetValue

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 224 · function

```
const FString & FAnalyticsEventAttribute::GetValue() const
```

Границы Ctags · строки 224–227

```
226 Возвращает AttrValueString
```

<a id="sym-1163301"></a>

## FAnalyticsEventAttribute::IsJsonFragment

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 229 · function

```
bool FAnalyticsEventAttribute::IsJsonFragment() const
```

Результат определяет оператор == для левого операнда AttrType и правого операнда AttrTypeEnum::JsonFragment.

AST · строки 229–232

```
231 Возвращает AttrType == AttrTypeEnum::JsonFragment
```

<a id="sym-1163302"></a>

## FAnalyticsEventAttribute::SetValue

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 235 · function

```
void FAnalyticsEventAttribute::SetValue(ValueType && InValue)
```

AST · строки 235–239

```
237 Записывает в const_cast<FString&>(AttrValueString) значение AnalyticsConversionToString(Forward<ValueType>(InValue))
238 Записывает в const_cast<AttrTypeEnum&>(AttrType) значение TIsArithmetic<typename TDecay<ValueType>::Type>::Value || std::is_same_v<typename TDecay<ValueType>::Type, FJsonNull> || std::is_same_v<typename TDecay<ValueType>::Type, FJsonFragment> ? AttrTypeEnum::JsonFragment : AttrTypeEnum::String
```

<a id="sym-1163303"></a>

## FAnalyticsEventAttribute::SwitchToJsonFragment

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 241 · function

```
void FAnalyticsEventAttribute::SwitchToJsonFragment()
```

AST · строки 241–244

```
243 Записывает в const_cast<AttrTypeEnum&>(AttrType) значение AttrTypeEnum::JsonFragment
```

<a id="sym-1163304"></a>

## ImplMakeAnalyticsEventAttributeArray::AddElement

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 254 · function

```
FORCENOINLINE void ImplMakeAnalyticsEventAttributeArray::AddElement(TArray<FAnalyticsEventAttribute,Allocator> & Attrs,const KeyType & Key,const ValueType & Value)
```

AST · строки 254–258

```
256 Операция — static_assert(std::is_convertible_v<KeyType, FString>, "Keys must be convertible to `FString`!");
257 Вызывает Attrs.Emplace(FString{Key}, Value)
```

<a id="sym-1163305"></a>

## ImplMakeAnalyticsEventAttributeArray::MakeArray

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 261 · function

```
void ImplMakeAnalyticsEventAttributeArray::MakeArray(TArray<FAnalyticsEventAttribute,Allocator> & Attrs)
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-1163306"></a>

## ImplMakeAnalyticsEventAttributeArray::MakeArray

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 267 · function

```
void ImplMakeAnalyticsEventAttributeArray::MakeArray(TArray<FAnalyticsEventAttribute,Allocator> & Attrs,KeyType && Key,ValueType && Value,RemainingArgTypes &&...RemainingArgs)
```

AST · строки 267–275

```
269 Операция — static_assert(sizeof...(RemainingArgs) % 2 == 0, "Must pass an even number of arguments.");
273 Вызывает AddElement<Allocator, std::decay_t<KeyType>, std::decay_t<ValueType>>(Attrs, Forward<KeyType>(Key), Forward<ValueType>(Value))
274 Вызывает MakeArray(Attrs, Forward<RemainingArgTypes>(RemainingArgs)...)
```

<a id="sym-1163307"></a>

## MakeAnalyticsEventAttributeArray

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 280 · function

```
TArray<FAnalyticsEventAttribute,Allocator> MakeAnalyticsEventAttributeArray(ArgTypes &&...Args)
```

AST · строки 280–286

```
282 Объявляет — TArray<FAnalyticsEventAttribute, Allocator> Attrs;
283 Вызывает Attrs.Empty(sizeof...(Args) / 2)
284 Вызывает ImplMakeAnalyticsEventAttributeArray::MakeArray(Attrs, Forward<ArgTypes>(Args)...)
285 Возвращает Attrs
```

<a id="sym-1163308"></a>

## AppendAnalyticsEventAttributeArray

Source/Runtime/Analytics/Analytics/Public/AnalyticsEventAttribute.h, строка 290 · function

```
TArray<FAnalyticsEventAttribute,Allocator> & AppendAnalyticsEventAttributeArray(TArray<FAnalyticsEventAttribute,Allocator> & Attrs,ArgTypes &&...Args)
```

Границы Ctags · строки 290–295

```
292 Вызывает Attrs.Reserve(Attrs.Num() + (sizeof...(Args) / 2))
293 Вызывает ImplMakeAnalyticsEventAttributeArray::MakeArray(Attrs, Forward<ArgTypes>(Args)...)
294 Возвращает Attrs
```

<a id="sym-1163309"></a>

## FAnalyticsPropertyStore::FAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 40 · prototype

```
FAnalyticsPropertyStore::FAnalyticsPropertyStore()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163101)

Комментарий исходника

```
Create an empty store.
```

<a id="sym-1163310"></a>

## FAnalyticsPropertyStore::~FAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 41 · prototype

```
FAnalyticsPropertyStore::~FAnalyticsPropertyStore()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163102)

<a id="sym-1163311"></a>

## FAnalyticsPropertyStore::FAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 43 · prototype

```
FAnalyticsPropertyStore::FAnalyticsPropertyStore(const FAnalyticsPropertyStore &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1163312"></a>

## FAnalyticsPropertyStore::FAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 44 · prototype

```
FAnalyticsPropertyStore::FAnalyticsPropertyStore(FAnalyticsPropertyStore &&)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1163313"></a>

## FAnalyticsPropertyStore::operator =

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 45 · prototype

```
FAnalyticsPropertyStore & FAnalyticsPropertyStore::operator =(const FAnalyticsPropertyStore &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1163314"></a>

## FAnalyticsPropertyStore::operator =

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 46 · prototype

```
FAnalyticsPropertyStore & FAnalyticsPropertyStore::operator =(FAnalyticsPropertyStore &&)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1163315"></a>

## FAnalyticsPropertyStore::Create

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 54 · prototype

```
bool FAnalyticsPropertyStore::Create(const FString & Pathname,uint32 CapacityHint=4* 1024)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163104)

Комментарий исходника

```
Create a new store, creating the file of the specified capacity and resetting the current state.
@param Pathname The path to the file to create.
@param CapacityHint The desired file capacity. The implementation has a minimum and maximum capacity to reserve.
@param true if the file was created and the store created, false otherwise.
```

<a id="sym-1163316"></a>

## FAnalyticsPropertyStore::Load

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 61 · prototype

```
bool FAnalyticsPropertyStore::Load(const FString & Pathname)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163105)

Комментарий исходника

```
Load the specified file in memory, resetting the current state.
@param Pathname The path to the file to open.
@return true if the file was loaded successuflly, false if the file doesn't exist, the file format/version is invalid or if the file is corrupted (failed checksum).
```

<a id="sym-1163317"></a>

## FAnalyticsPropertyStore::IsValid

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 64 · function

```
bool FAnalyticsPropertyStore::IsValid() const
```

Результат определяет оператор != для левого операнда FileHandle и правого операнда nullptr.

AST · строки 64–64

```
64 Возвращает FileHandle != nullptr
```

<a id="sym-1163318"></a>

## FAnalyticsPropertyStore::Num

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 67 · prototype

```
uint32 FAnalyticsPropertyStore::Num() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163106)

Комментарий исходника

```
~ IAnalyticsPropertyStore interface
```

<a id="sym-1163319"></a>

## FAnalyticsPropertyStore::Contains

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 68 · prototype

```
bool FAnalyticsPropertyStore::Contains(const FString & Key) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163107)

<a id="sym-1163320"></a>

## FAnalyticsPropertyStore::Remove

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 69 · prototype

```
bool FAnalyticsPropertyStore::Remove(const FString & Key)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163108)

<a id="sym-1163321"></a>

## FAnalyticsPropertyStore::RemoveAll

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 70 · prototype

```
void FAnalyticsPropertyStore::RemoveAll()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163109)

<a id="sym-1163322"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 71 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int32 Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163110)

<a id="sym-1163323"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 72 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint32 Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163111)

<a id="sym-1163324"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 73 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int64 Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163112)

<a id="sym-1163325"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 74 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint64 Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163113)

<a id="sym-1163326"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 75 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,float Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163114)

<a id="sym-1163327"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 76 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,double Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163115)

<a id="sym-1163328"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 77 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,bool Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163116)

<a id="sym-1163329"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 78 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FString & Value,uint32 CharCountCapacityHint=0)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163117)

<a id="sym-1163330"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 79 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FDateTime & Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163118)

<a id="sym-1163331"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 80 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int32 Value,const TFunction<bool (const int32 *,const int32 &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163119)

<a id="sym-1163332"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 81 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint32 Value,const TFunction<bool (const uint32 *,const uint32 &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163122)

<a id="sym-1163333"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 82 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,int64 Value,const TFunction<bool (const int64 *,const int64 &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163125)

<a id="sym-1163334"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 83 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,uint64 Value,const TFunction<bool (const uint64 *,const uint64 &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163128)

<a id="sym-1163335"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 84 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,float Value,const TFunction<bool (const float *,const float &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163131)

<a id="sym-1163336"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 85 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,double Value,const TFunction<bool (const double *,const double &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163134)

<a id="sym-1163337"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 86 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,bool Value,const TFunction<bool (const bool *,const bool &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163137)

<a id="sym-1163338"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 87 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FString & Value,const TFunction<bool (const FString *,const FString &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163140)

<a id="sym-1163339"></a>

## FAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 88 · prototype

```
EStatusCode FAnalyticsPropertyStore::Set(const FString & Key,const FDateTime & Value,const TFunction<bool (const FDateTime *,const FDateTime &)> & ConditionFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163143)

<a id="sym-1163340"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 89 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (int32 &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163146)

<a id="sym-1163341"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 90 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (uint32 &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163149)

<a id="sym-1163342"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 91 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (int64 &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163152)

<a id="sym-1163343"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 92 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (uint64 &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163155)

<a id="sym-1163344"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 93 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (float &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163158)

<a id="sym-1163345"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 94 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (double &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163161)

<a id="sym-1163346"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 95 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (bool &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163164)

<a id="sym-1163347"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 96 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (FString &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163167)

<a id="sym-1163348"></a>

## FAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 97 · prototype

```
EStatusCode FAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (FDateTime &)> & UpdateFn)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163170)

<a id="sym-1163349"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 98 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163173)

<a id="sym-1163350"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 99 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163174)

<a id="sym-1163351"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 100 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163175)

<a id="sym-1163352"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 101 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163176)

<a id="sym-1163353"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 102 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,float & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163177)

<a id="sym-1163354"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 103 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,double & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163178)

<a id="sym-1163355"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 104 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163179)

<a id="sym-1163356"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 105 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163180)

<a id="sym-1163357"></a>

## FAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 106 · prototype

```
EStatusCode FAnalyticsPropertyStore::Get(const FString & Key,FDateTime & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163181)

<a id="sym-1163358"></a>

## FAnalyticsPropertyStore::VisitAll

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 107 · prototype

```
void FAnalyticsPropertyStore::VisitAll(const TFunction<void (FAnalyticsEventAttribute &&)> & VisitFn) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163190)

<a id="sym-1163359"></a>

## FAnalyticsPropertyStore::Flush

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 122 · prototype

```
bool FAnalyticsPropertyStore::Flush(bool bAsync=false,const FTimespan & Timeout=FTimespan::MaxValue ())
```

[Разбор связанной реализации](symbols-1164.md#sym-1163191)

Комментарий исходника

```
Flushes cached values to disk. Only one thread can flush at a time, causing possible latency if a flush is alreary happenning.
@param bAsync Whether the data in flushed in a background thread or in the calling thread.
@param Timeout Maximum time to wait before the flush starts (synchronous) or get scheduled (asynchronous). FTimespan::Zero() means no waiting.
@return True if the flush was executed (synchronous) or scheduled (asynchronous), false if the operation timed out.

@code
  Store.Flush(); // Flush in the calling thread, block until all threads has finished flushing.
  Store.Flush(false, FTimespan::Zero()); // Flush in the calling thread if possible, return immediatedly if another thread is already flushing.
  Store.Flush(true, FTimespan::Zero()); // Flush in a backgroud thread if no other thread is flushing, return immediatedly if another flushing task is running.
  Store.Flush(true);  // Flush in a background thread, might block if a thread is already flushing. (It doesn't queue several tasks).
@endcode
```

<a id="sym-1163360"></a>

## FAnalyticsPropertyStore::FFlushWorker::FFlushWorker

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 145 · prototype

```
FAnalyticsPropertyStore::FFlushWorker::FFlushWorker(FAnalyticsPropertyStore & InStore)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163195)

<a id="sym-1163361"></a>

## FAnalyticsPropertyStore::FFlushWorker::DoWork

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 146 · prototype

```
void FAnalyticsPropertyStore::FFlushWorker::DoWork()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163196)

<a id="sym-1163362"></a>

## FAnalyticsPropertyStore::FFlushWorker::GetStatId

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 147 · function

```
TStatId FAnalyticsPropertyStore::FFlushWorker::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает TStatId()
```

<a id="sym-1163363"></a>

## FAnalyticsPropertyStore::FFlushWorker::Name

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 148 · function

```
const TCHAR * FAnalyticsPropertyStore::FFlushWorker::Name()
```

Возвращает результат TEXT с аргументами "AnalyticsPropertyStoreWorker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает TEXT("AnalyticsPropertyStoreWorker")
```

<a id="sym-1163364"></a>

## FAnalyticsPropertyStore::SetFixedSizeValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 156 · prototype

```
EStatusCode FAnalyticsPropertyStore::SetFixedSizeValueInternal(const FString & Key,ETypeCode TypeCode,const uint8 * Value,uint32 Size)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163182)

<a id="sym-1163365"></a>

## FAnalyticsPropertyStore::GetFixedSizeValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 157 · prototype

```
EStatusCode FAnalyticsPropertyStore::GetFixedSizeValueInternal(const FString & Key,ETypeCode TypeCode,uint8 * OutValue,uint32 Size) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163183)

<a id="sym-1163366"></a>

## FAnalyticsPropertyStore::SetStringValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 158 · prototype

```
EStatusCode FAnalyticsPropertyStore::SetStringValueInternal(const FString & Key,const FString & Value,uint32 CharCountCapacityHint=0)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163184)

<a id="sym-1163367"></a>

## FAnalyticsPropertyStore::GetStringValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 159 · prototype

```
EStatusCode FAnalyticsPropertyStore::GetStringValueInternal(const FString & Key,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163186)

<a id="sym-1163368"></a>

## FAnalyticsPropertyStore::SetDateTimeValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 160 · prototype

```
EStatusCode FAnalyticsPropertyStore::SetDateTimeValueInternal(const FString & Key,const FDateTime & Value)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163187)

<a id="sym-1163369"></a>

## FAnalyticsPropertyStore::GetDateTimeValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 161 · prototype

```
EStatusCode FAnalyticsPropertyStore::GetDateTimeValueInternal(const FString & Key,FDateTime & OutValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163188)

<a id="sym-1163370"></a>

## FAnalyticsPropertyStore::Defragment

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 162 · prototype

```
void FAnalyticsPropertyStore::Defragment()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163189)

<a id="sym-1163371"></a>

## FAnalyticsPropertyStore::IsFixedSize

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 163 · function

```
bool FAnalyticsPropertyStore::IsFixedSize(ETypeCode Type) const
```

Результат определяет оператор != для левого операнда Type и правого операнда ETypeCode::Str.

AST · строки 163–163

```
163 Возвращает Type != ETypeCode::Str
```

<a id="sym-1163372"></a>

## FAnalyticsPropertyStore::IsDead

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 164 · function

```
bool FAnalyticsPropertyStore::IsDead(ETypeCode Type) const
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ETypeCode::Dead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает EnumHasAnyFlags(Type, ETypeCode::Dead)
```

<a id="sym-1163373"></a>

## FAnalyticsPropertyStore::RawType

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 165 · function

```
ETypeCode FAnalyticsPropertyStore::RawType(ETypeCode Type) const
```

AST · строки 165–165

```
165 Возвращает Type & ETypeCode::RawMask
```

<a id="sym-1163374"></a>

## FAnalyticsPropertyStore::FlushInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 166 · prototype

```
void FAnalyticsPropertyStore::FlushInternal(const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163194)

<a id="sym-1163375"></a>

## FAnalyticsPropertyStore::Reset

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 167 · prototype

```
void FAnalyticsPropertyStore::Reset()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163103)

<a id="sym-1163376"></a>

## FAnalyticsPropertyStore::SetFixedSizeValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 170 · function

```
IAnalyticsPropertyStore::EStatusCode FAnalyticsPropertyStore::SetFixedSizeValueInternal(const FString & Key,ETypeCode TypeCode,T Value)
```

AST · строки 170–173

```
172 Возвращает SetFixedSizeValueInternal(Key, TypeCode, reinterpret_cast<const uint8*>(&Value), sizeof(Value))
```

<a id="sym-1163377"></a>

## FAnalyticsPropertyStore::GetFixedSizeValueInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 176 · function

```
EStatusCode FAnalyticsPropertyStore::GetFixedSizeValueInternal(const FString & Key,ETypeCode TypeCode,T & OutValue) const
```

AST · строки 176–179

```
178 Возвращает GetFixedSizeValueInternal(Key, TypeCode, reinterpret_cast<uint8*>(&OutValue), sizeof(OutValue))
```

<a id="sym-1163378"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Analytics/Analytics/Public/AnalyticsPropertyStore.h, строка 193 · prototype

```
ENUM_CLASS_FLAGS(FAnalyticsPropertyStore::ETypeCode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1163379"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Analytics/Analytics/Public/AnalyticsProviderConfigurationDelegate.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FString,FAnalyticsProviderConfigurationDelegate,const FString &,bool)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FAnalyticsProviderConfigurationDelegate,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1163380"></a>

## FAnalyticsSpan::FAnalyticsSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 16 · function

```
FAnalyticsSpan::FAnalyticsSpan(FName SpanName)
```

AST · строки 16–16

```
16 Инициализирует — : IAnalyticsSpan(SpanName), Name(SpanName)
16 Пустое тело функции.
```

<a id="sym-1163381"></a>

## FAnalyticsSpan::~FAnalyticsSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 17 · prototype

```
FAnalyticsSpan::~FAnalyticsSpan()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163382"></a>

## FAnalyticsSpan::SetProvider

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 20 · prototype

```
void FAnalyticsSpan::SetProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163198)

Комментарий исходника

```
Public IAnalyticsSpan implementation
```

<a id="sym-1163383"></a>

## FAnalyticsSpan::Start

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 21 · prototype

```
void FAnalyticsSpan::Start(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163202)

<a id="sym-1163384"></a>

## FAnalyticsSpan::End

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 22 · prototype

```
void FAnalyticsSpan::End(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163204)

<a id="sym-1163385"></a>

## FAnalyticsSpan::AddAttributes

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 23 · prototype

```
void FAnalyticsSpan::AddAttributes(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163205)

<a id="sym-1163386"></a>

## FAnalyticsSpan::RecordEvent

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 24 · prototype

```
void FAnalyticsSpan::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163206)

<a id="sym-1163387"></a>

## FAnalyticsSpan::GetName

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 25 · prototype

```
const FName & FAnalyticsSpan::GetName() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163207)

<a id="sym-1163388"></a>

## FAnalyticsSpan::GetAttributes

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 26 · prototype

```
const TArray<FAnalyticsEventAttribute> & FAnalyticsSpan::GetAttributes() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163209)

<a id="sym-1163389"></a>

## FAnalyticsSpan::SetStackDepth

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 27 · prototype

```
void FAnalyticsSpan::SetStackDepth(uint32 Depth)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163199)

<a id="sym-1163390"></a>

## FAnalyticsSpan::GetStackDepth

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 28 · prototype

```
uint32 FAnalyticsSpan::GetStackDepth() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163210)

<a id="sym-1163391"></a>

## FAnalyticsSpan::GetElapsedTime

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 29 · prototype

```
double FAnalyticsSpan::GetElapsedTime()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163200)

<a id="sym-1163392"></a>

## FAnalyticsSpan::GetDuration

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 30 · prototype

```
double FAnalyticsSpan::GetDuration() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163201)

<a id="sym-1163393"></a>

## FAnalyticsSpan::GetIsActive

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 31 · prototype

```
bool FAnalyticsSpan::GetIsActive() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163203)

<a id="sym-1163394"></a>

## FAnalyticsSpan::GetId

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 32 · prototype

```
FGuid FAnalyticsSpan::GetId() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163208)

<a id="sym-1163395"></a>

## FAnalyticsTracer::FAnalyticsTracer

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 55 · function

```
FAnalyticsTracer::FAnalyticsTracer()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1163396"></a>

## FAnalyticsTracer::~FAnalyticsTracer

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 56 · prototype

```
FAnalyticsTracer::~FAnalyticsTracer()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163397"></a>

## FAnalyticsTracer::StartSession

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 59 · prototype

```
void FAnalyticsTracer::StartSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163213)

Комментарий исходника

```
Public IAnalyticsTracer implementation
```

<a id="sym-1163398"></a>

## FAnalyticsTracer::EndSession

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 60 · prototype

```
void FAnalyticsTracer::EndSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163214)

<a id="sym-1163399"></a>

## FAnalyticsTracer::SetProvider

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 61 · prototype

```
void FAnalyticsTracer::SetProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163211)

<a id="sym-1163400"></a>

## FAnalyticsTracer::StartSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 62 · prototype

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::StartSpan(const FName Name,TSharedPtr<IAnalyticsSpan> ParentSpan,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163215)

<a id="sym-1163401"></a>

## FAnalyticsTracer::EndSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 63 · prototype

```
bool FAnalyticsTracer::EndSpan(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163219)

<a id="sym-1163402"></a>

## FAnalyticsTracer::GetCurrentSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 64 · prototype

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetCurrentSpan() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163212)

<a id="sym-1163403"></a>

## FAnalyticsTracer::GetSessionSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 65 · prototype

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetSessionSpan() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163221)

<a id="sym-1163404"></a>

## FAnalyticsTracer::GetSpan

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 66 · prototype

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetSpan(const FName Name)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163223)

<a id="sym-1163405"></a>

## FAnalyticsTracer::StartSpanInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 70 · prototype

```
bool FAnalyticsTracer::StartSpanInternal(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163218)

<a id="sym-1163406"></a>

## FAnalyticsTracer::EndSpanInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 71 · prototype

```
bool FAnalyticsTracer::EndSpanInternal(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163220)

<a id="sym-1163407"></a>

## FAnalyticsTracer::GetSpanInternal

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 72 · prototype

```
TSharedPtr<IAnalyticsSpan> FAnalyticsTracer::GetSpanInternal(const FName Name)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163222)

<a id="sym-1163408"></a>

## FAnalyticsTracer::BeginRegion

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 73 · prototype

```
void FAnalyticsTracer::BeginRegion(TSharedPtr<IAnalyticsSpan> Span)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163216)

<a id="sym-1163409"></a>

## FAnalyticsTracer::EndRegion

Source/Runtime/Analytics/Analytics/Public/AnalyticsTracer.h, строка 74 · prototype

```
void FAnalyticsTracer::EndRegion(TSharedPtr<IAnalyticsSpan> Span)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163217)

<a id="sym-1163410"></a>

## IAnalyticsPropertyStore::~IAnalyticsPropertyStore

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 30 · prototype

```
IAnalyticsPropertyStore::~IAnalyticsPropertyStore()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163411"></a>

## IAnalyticsPropertyStore::Num

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 35 · prototype

```
uint32 IAnalyticsPropertyStore::Num() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163412"></a>

## IAnalyticsPropertyStore::Contains

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 40 · prototype

```
bool IAnalyticsPropertyStore::Contains(const FString & Key) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163413"></a>

## IAnalyticsPropertyStore::Remove

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 46 · prototype

```
bool IAnalyticsPropertyStore::Remove(const FString & Key)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163414"></a>

## IAnalyticsPropertyStore::RemoveAll

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 51 · prototype

```
void IAnalyticsPropertyStore::RemoveAll()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163415"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 60 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,int32 Value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163416"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 61 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,uint32 Value)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163417"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 62 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,int64 Value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163418"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 63 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,uint64 Value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163419"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 64 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,float Value)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163420"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 65 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,double Value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163421"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 66 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,bool Value)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163422"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 67 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,const FString & Value,uint32 CharCountCapacityHint=0)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163423"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 68 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,const FDateTime & Value)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163424"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 83 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,int32 Value,const TFunction<bool (const int32 *,const int32 &)> & ConditionFn)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163425"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 84 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,uint32 Value,const TFunction<bool (const uint32 *,const uint32 &)> & ConditionFn)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163426"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 85 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,int64 Value,const TFunction<bool (const int64 *,const int64 &)> & ConditionFn)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163427"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 86 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,uint64 Value,const TFunction<bool (const uint64 *,const uint64 &)> & ConditionFn)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163428"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 87 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,float Value,const TFunction<bool (const float *,const float &)> & ConditionFn)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163429"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 88 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,double Value,const TFunction<bool (const double *,const double &)> & ConditionFn)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163430"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 89 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,bool Value,const TFunction<bool (const bool *,const bool &)> & ConditionFn)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163431"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 90 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,const FString & Value,const TFunction<bool (const FString *,const FString &)> & ConditionFn)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163432"></a>

## IAnalyticsPropertyStore::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 91 · prototype

```
EStatusCode IAnalyticsPropertyStore::Set(const FString & Key,const FDateTime & Value,const TFunction<bool (const FDateTime *,const FDateTime &)> & ConditionFn)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163433"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 103 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (int32 &)> & UpdateFn)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163434"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 104 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (uint32 &)> & UpdateFn)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163435"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 105 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (int64 &)> & UpdateFn)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163436"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 106 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (uint64 &)> & UpdateFn)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163437"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 107 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (float &)> & UpdateFn)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163438"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 108 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (double &)> & UpdateFn)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163439"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 109 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (bool &)> & UpdateFn)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163440"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 110 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (FString &)> & UpdateFn)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163441"></a>

## IAnalyticsPropertyStore::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 111 · prototype

```
EStatusCode IAnalyticsPropertyStore::Update(const FString & Key,const TFunction<bool (FDateTime &)> & UpdateFn)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163442"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 122 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,int32 & OutValue) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163443"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 123 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,uint32 & OutValue) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163444"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 124 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,int64 & OutValue) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163445"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 125 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,uint64 & OutValue) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163446"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 126 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,float & OutValue) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163447"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 127 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,double & OutValue) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163448"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 128 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,bool & OutValue) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163449"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 129 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,FString & OutValue) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163450"></a>

## IAnalyticsPropertyStore::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 130 · prototype

```
EStatusCode IAnalyticsPropertyStore::Get(const FString & Key,FDateTime & OutValue) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163451"></a>

## IAnalyticsPropertyStore::VisitAll

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 136 · prototype

```
void IAnalyticsPropertyStore::VisitAll(const TFunction<void (FAnalyticsEventAttribute &&)> & VisitFn) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163452"></a>

## IAnalyticsPropertyStore::Flush

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 144 · prototype

```
bool IAnalyticsPropertyStore::Flush(bool bAsync=false,const FTimespan & Timeout=FTimespan::MaxValue ())
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163453"></a>

## TAnalyticsProperty::TAnalyticsProperty

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 161 · function

```
TAnalyticsProperty::TAnalyticsProperty(const TCHAR * InKey)
```

AST · строки 161–161

```
161 Инициализирует — : Key(InKey)
161 Пустое тело функции.
```

<a id="sym-1163454"></a>

## TAnalyticsProperty::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 163 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Set(IAnalyticsPropertyStore * Store,const T & Value) const
```

Возвращает результат Store->Set с аргументами Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает Store->Set(Key, Value)
```

<a id="sym-1163455"></a>

## TAnalyticsProperty::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 164 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Set(IAnalyticsPropertyStore * Store,const T & Value,const TFunction<bool (const T *,const T &)> & ConditionFn) const
```

Возвращает результат Store->Set с аргументами Key, Value, ConditionFn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Store->Set(Key, Value, ConditionFn)
```

<a id="sym-1163456"></a>

## TAnalyticsProperty::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 165 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Get(IAnalyticsPropertyStore * Store,T & OutValue) const
```

Возвращает результат Store->Get с аргументами Key, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает Store->Get(Key, OutValue)
```

<a id="sym-1163457"></a>

## TAnalyticsProperty::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 166 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Update(IAnalyticsPropertyStore * Store,const TFunction<bool (T & InOutValue)> & UpdateFn) const
```

Возвращает результат Store->Update с аргументами Key, UpdateFn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Store->Update(Key, UpdateFn)
```

<a id="sym-1163458"></a>

## TAnalyticsProperty::TAnalyticsProperty

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 176 · function

```
TAnalyticsProperty::TAnalyticsProperty(const TCHAR * InKey)
```

AST · строки 176–176

```
176 Инициализирует — : Key(InKey)
176 Пустое тело функции.
```

<a id="sym-1163459"></a>

## TAnalyticsProperty::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 178 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Set(IAnalyticsPropertyStore * Store,const FString & Value,uint32 CharCountCapacityHint=0) const
```

Возвращает результат Store->Set с аргументами Key, Value, CharCountCapacityHint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает Store->Set(Key, Value, CharCountCapacityHint)
```

<a id="sym-1163460"></a>

## TAnalyticsProperty::Set

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 179 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Set(IAnalyticsPropertyStore * Store,const FString & Value,const TFunction<bool (const FString *,const FString &)> & ConditionFn) const
```

Возвращает результат Store->Set с аргументами Key, Value, ConditionFn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает Store->Set(Key, Value, ConditionFn)
```

<a id="sym-1163461"></a>

## TAnalyticsProperty::Get

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 180 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Get(IAnalyticsPropertyStore * Store,FString & OutValue) const
```

Возвращает результат Store->Get с аргументами Key, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает Store->Get(Key, OutValue)
```

<a id="sym-1163462"></a>

## TAnalyticsProperty::Update

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsPropertyStore.h, строка 181 · function

```
IAnalyticsPropertyStore::EStatusCode TAnalyticsProperty::Update(IAnalyticsPropertyStore * Store,const TFunction<bool (FString & InOutValue)> & UpdateFn) const
```

Возвращает результат Store->Update с аргументами Key, UpdateFn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает Store->Update(Key, UpdateFn)
```

<a id="sym-1163463"></a>

## LexToString

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 21 · prototype

```
const TCHAR * LexToString(EAnalyticsRecordEventMode Mode)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163224)

<a id="sym-1163464"></a>

## IAnalyticsProvider::StartSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 65 · function

```
bool IAnalyticsProvider::StartSession()
```

AST · строки 65–68

```
67 Возвращает StartSession(TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163465"></a>

## IAnalyticsProvider::StartSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 75 · prototype

```
bool IAnalyticsProvider::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163466"></a>

## IAnalyticsProvider::StartSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 82 · function

```
bool IAnalyticsProvider::StartSession(const FAnalyticsEventAttribute & Attribute)
```

Возвращает результат StartSession с аргументами TArray<FAnalyticsEventAttribute> { Attribute }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает StartSession(TArray<FAnalyticsEventAttribute> { Attribute })
```

<a id="sym-1163467"></a>

## IAnalyticsProvider::StartSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 93 · function

```
bool IAnalyticsProvider::StartSession(const FString & ParamName,const FString & ParamValue)
```

AST · строки 93–96

```
95 Возвращает StartSession(TArray<FAnalyticsEventAttribute> { FAnalyticsEventAttribute(ParamName, ParamValue) })
```

<a id="sym-1163468"></a>

## IAnalyticsProvider::EndSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 101 · prototype

```
void IAnalyticsProvider::EndSession()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163469"></a>

## IAnalyticsProvider::GetSessionID

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 106 · prototype

```
FString IAnalyticsProvider::GetSessionID() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163470"></a>

## IAnalyticsProvider::SetSessionID

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 114 · prototype

```
bool IAnalyticsProvider::SetSessionID(const FString & InSessionID)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163471"></a>

## IAnalyticsProvider::FlushEvents

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 122 · prototype

```
void IAnalyticsProvider::FlushEvents()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163472"></a>

## IAnalyticsProvider::SetUserID

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 130 · prototype

```
void IAnalyticsProvider::SetUserID(const FString & InUserID)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163473"></a>

## IAnalyticsProvider::GetUserID

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 136 · prototype

```
FString IAnalyticsProvider::GetUserID() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163474"></a>

## IAnalyticsProvider::SetDefaultEventAttributes

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 144 · prototype

```
void IAnalyticsProvider::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163475"></a>

## IAnalyticsProvider::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 149 · prototype

```
TArray<FAnalyticsEventAttribute> IAnalyticsProvider::GetDefaultEventAttributesSafe() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163476"></a>

## IAnalyticsProvider::GetDefaultEventAttributeCount

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 156 · prototype

```
int32 IAnalyticsProvider::GetDefaultEventAttributeCount() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163477"></a>

## IAnalyticsProvider::GetDefaultEventAttribute

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 164 · prototype

```
FAnalyticsEventAttribute IAnalyticsProvider::GetDefaultEventAttribute(int AttributeIndex) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163478"></a>

## IAnalyticsProvider::SetBuildInfo

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 169 · function

```
void IAnalyticsProvider::SetBuildInfo(const FString & InBuildInfo)
```

AST · строки 169–172

```
171 Вызывает RecordEvent(TEXT("BuildInfo"), TArray<FAnalyticsEventAttribute> { FAnalyticsEventAttribute(TEXT("BuildInfo"), InBuildInfo) })
```

<a id="sym-1163479"></a>

## IAnalyticsProvider::SetGender

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 177 · function

```
void IAnalyticsProvider::SetGender(const FString & InGender)
```

AST · строки 177–180

```
179 Вызывает RecordEvent(TEXT("Gender"), TArray<FAnalyticsEventAttribute> { FAnalyticsEventAttribute(TEXT("Gender"), InGender) })
```

<a id="sym-1163480"></a>

## IAnalyticsProvider::SetLocation

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 185 · function

```
void IAnalyticsProvider::SetLocation(const FString & InLocation)
```

AST · строки 185–188

```
187 Вызывает RecordEvent(TEXT("Location"), TArray<FAnalyticsEventAttribute> { FAnalyticsEventAttribute(TEXT("Location"), InLocation) })
```

<a id="sym-1163481"></a>

## IAnalyticsProvider::SetAge

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 193 · function

```
void IAnalyticsProvider::SetAge(const int32 InAge)
```

AST · строки 193–196

```
195 Вызывает RecordEvent(TEXT("Age"), TArray<FAnalyticsEventAttribute> { FAnalyticsEventAttribute(TEXT("Age"), InAge) })
```

<a id="sym-1163482"></a>

## IAnalyticsProvider::RecordEvent

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 204 · prototype

```
void IAnalyticsProvider::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163483"></a>

## IAnalyticsProvider::RecordEvent

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 213 · function

```
void IAnalyticsProvider::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

Передаёт управление RecordEvent с аргументами EventName, Attributes. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает RecordEvent(EventName, Attributes)
```

<a id="sym-1163484"></a>

## IAnalyticsProvider::RecordEvent

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 223 · function

```
void IAnalyticsProvider::RecordEvent(const FString & EventName)
```

AST · строки 223–226

```
225 Вызывает RecordEvent(EventName, TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163485"></a>

## IAnalyticsProvider::RecordEvent

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 234 · function

```
void IAnalyticsProvider::RecordEvent(const FString & EventName,const FAnalyticsEventAttribute & Attribute)
```

Передаёт управление RecordEvent с аргументами EventName, TArray<FAnalyticsEventAttribute> { Attribute }. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает RecordEvent(EventName, TArray<FAnalyticsEventAttribute> { Attribute })
```

<a id="sym-1163486"></a>

## IAnalyticsProvider::RecordEvent

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 246 · function

```
void IAnalyticsProvider::RecordEvent(const FString & EventName,const FString & ParamName,const FString & ParamValue)
```

AST · строки 246–249

```
248 Вызывает RecordEvent(EventName, TArray<FAnalyticsEventAttribute> { FAnalyticsEventAttribute(ParamName, ParamValue) })
```

<a id="sym-1163487"></a>

## IAnalyticsProvider::RecordItemPurchase

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 262 · function

```
void IAnalyticsProvider::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

AST · строки 262–268

```
264 Объявляет — TArray<FAnalyticsEventAttribute> Params;
265 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("Currency"), Currency))
266 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("PerItemCost"), PerItemCost))
267 Вызывает RecordItemPurchase(ItemId, ItemQuantity, Params)
```

<a id="sym-1163488"></a>

## IAnalyticsProvider::RecordItemPurchase

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 280 · function

```
void IAnalyticsProvider::RecordItemPurchase(const FString & ItemId,int ItemQuantity,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 280–286

```
282 Объявляет — TArray<FAnalyticsEventAttribute> Params(EventAttrs);
283 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("ItemId"), ItemId))
284 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("ItemQuantity"), ItemQuantity))
285 Вызывает RecordEvent(TEXT("Item Purchase"), Params)
```

<a id="sym-1163489"></a>

## IAnalyticsProvider::RecordItemPurchase

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 297 · function

```
void IAnalyticsProvider::RecordItemPurchase(const FString & ItemId,int ItemQuantity)
```

AST · строки 297–300

```
299 Вызывает RecordItemPurchase(ItemId, ItemQuantity, TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163490"></a>

## IAnalyticsProvider::RecordCurrencyPurchase

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 314 · function

```
void IAnalyticsProvider::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST · строки 314–321

```
316 Объявляет — TArray<FAnalyticsEventAttribute> Params;
317 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("RealCurrencyType"), RealCurrencyType))
318 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("RealMoneyCost"), RealMoneyCost))
319 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("PaymentProvider"), PaymentProvider))
320 Вызывает RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount, Params)
```

<a id="sym-1163491"></a>

## IAnalyticsProvider::RecordCurrencyPurchase

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 333 · function

```
void IAnalyticsProvider::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 333–339

```
335 Объявляет — TArray<FAnalyticsEventAttribute> Params(EventAttrs);
336 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("GameCurrencyType"), GameCurrencyType))
337 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("GameCurrencyAmount"), GameCurrencyAmount))
338 Вызывает RecordEvent(TEXT("Currency Purchase"), Params)
```

<a id="sym-1163492"></a>

## IAnalyticsProvider::RecordCurrencyPurchase

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 350 · function

```
void IAnalyticsProvider::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST · строки 350–353

```
352 Вызывает RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount, TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163493"></a>

## IAnalyticsProvider::RecordCurrencyGiven

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 364 · function

```
void IAnalyticsProvider::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST · строки 364–367

```
366 Вызывает RecordCurrencyGiven(GameCurrencyType, GameCurrencyAmount, TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163494"></a>

## IAnalyticsProvider::RecordCurrencyGiven

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 379 · function

```
void IAnalyticsProvider::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 379–385

```
381 Объявляет — TArray<FAnalyticsEventAttribute> Params(EventAttrs);
382 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("GameCurrencyType"), GameCurrencyType))
383 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("GameCurrencyAmount"), GameCurrencyAmount))
384 Вызывает RecordEvent(TEXT("Currency Given"), Params)
```

<a id="sym-1163495"></a>

## IAnalyticsProvider::RecordError

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 396 · function

```
void IAnalyticsProvider::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 396–401

```
398 Объявляет — TArray<FAnalyticsEventAttribute> Params(EventAttrs);
399 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("Error"), *Error))
400 Вызывает RecordEvent(TEXT("Game Error"), Params)
```

<a id="sym-1163496"></a>

## IAnalyticsProvider::RecordError

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 411 · function

```
void IAnalyticsProvider::RecordError(const FString & Error)
```

AST · строки 411–414

```
413 Вызывает RecordError(Error, TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163497"></a>

## IAnalyticsProvider::RecordProgress

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 424 · function

```
void IAnalyticsProvider::RecordProgress(const FString & ProgressType,const TArray<FString> & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 424–440

```
426 Объявляет — TArray<FAnalyticsEventAttribute> Params(EventAttrs);
427 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("ProgressType"), *ProgressType))
428 Объявляет — FString Hierarchy;
430 Цикл — for (int32 Index = 0; Index < ProgressHierarchy.Num(); Index++)
432   Обновляет Hierarchy операцией += с ProgressHierarchy[Index]
433   Если (Index + 1 < ProgressHierarchy.Num())
435     Обновляет Hierarchy операцией += с TEXT(".")
438 Вызывает Params.Add(FAnalyticsEventAttribute(TEXT("ProgressHierarchy"), *Hierarchy))
439 Вызывает RecordEvent(TEXT("Progression"), Params)
```

<a id="sym-1163498"></a>

## IAnalyticsProvider::RecordProgress

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 450 · function

```
void IAnalyticsProvider::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy)
```

AST · строки 450–455

```
452 Объявляет — TArray<FString> Hierarchy;
453 Вызывает Hierarchy.Add(ProgressHierarchy)
454 Вызывает RecordProgress(ProgressType, Hierarchy, TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163499"></a>

## IAnalyticsProvider::RecordProgress

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 465 · function

```
void IAnalyticsProvider::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 465–470

```
467 Объявляет — TArray<FString> Hierarchy;
468 Вызывает Hierarchy.Add(ProgressHierarchy)
469 Вызывает RecordProgress(ProgressType, Hierarchy, EventAttrs)
```

<a id="sym-1163500"></a>

## IAnalyticsProvider::~IAnalyticsProvider

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProvider.h, строка 472 · prototype

```
IAnalyticsProvider::~IAnalyticsProvider()
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163501"></a>

## IAnalyticsProviderModule::CreateAnalyticsProvider

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsProviderModule.h, строка 15 · prototype

```
TSharedPtr<IAnalyticsProvider> IAnalyticsProviderModule::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163502"></a>

## IAnalyticsSpan::IAnalyticsSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 24 · function

```
IAnalyticsSpan::IAnalyticsSpan(const FName Name)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1163503"></a>

## IAnalyticsSpan::~IAnalyticsSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 25 · prototype

```
IAnalyticsSpan::~IAnalyticsSpan()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163504"></a>

## IAnalyticsSpan::SetProvider

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 28 · prototype

```
void IAnalyticsSpan::SetProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163505"></a>

## IAnalyticsSpan::Start

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 31 · prototype

```
void IAnalyticsSpan::Start(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163506"></a>

## IAnalyticsSpan::End

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 34 · prototype

```
void IAnalyticsSpan::End(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163507"></a>

## IAnalyticsSpan::AddAttributes

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 37 · prototype

```
void IAnalyticsSpan::AddAttributes(const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163508"></a>

## IAnalyticsSpan::RecordEvent

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 40 · prototype

```
void IAnalyticsSpan::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163509"></a>

## IAnalyticsSpan::GetName

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 43 · prototype

```
const FName & IAnalyticsSpan::GetName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163510"></a>

## IAnalyticsSpan::GetAttributes

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 46 · prototype

```
const TArray<FAnalyticsEventAttribute> & IAnalyticsSpan::GetAttributes() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163511"></a>

## IAnalyticsSpan::SetStackDepth

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 49 · prototype

```
void IAnalyticsSpan::SetStackDepth(uint32 Depth)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163512"></a>

## IAnalyticsSpan::GetStackDepth

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 52 · prototype

```
uint32 IAnalyticsSpan::GetStackDepth() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163513"></a>

## IAnalyticsSpan::GetDuration

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 55 · prototype

```
double IAnalyticsSpan::GetDuration() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163514"></a>

## IAnalyticsSpan::GetElapsedTime

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 58 · prototype

```
double IAnalyticsSpan::GetElapsedTime()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163515"></a>

## IAnalyticsSpan::GetIsActive

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 61 · prototype

```
bool IAnalyticsSpan::GetIsActive() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163516"></a>

## IAnalyticsSpan::GetId

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 64 · prototype

```
FGuid IAnalyticsSpan::GetId() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163517"></a>

## IAnalyticsTracer::IAnalyticsTracer

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 79 · function

```
IAnalyticsTracer::IAnalyticsTracer()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1163518"></a>

## IAnalyticsTracer::~IAnalyticsTracer

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 80 · prototype

```
IAnalyticsTracer::~IAnalyticsTracer()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163519"></a>

## IAnalyticsTracer::StartSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 83 · prototype

```
void IAnalyticsTracer::StartSession()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163520"></a>

## IAnalyticsTracer::EndSession

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 86 · prototype

```
void IAnalyticsTracer::EndSession()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163521"></a>

## IAnalyticsTracer::SetProvider

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 89 · prototype

```
void IAnalyticsTracer::SetProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163522"></a>

## IAnalyticsTracer::StartSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 92 · prototype

```
TSharedPtr<IAnalyticsSpan> IAnalyticsTracer::StartSpan(const FName Name,TSharedPtr<IAnalyticsSpan> ParentSpan=TSharedPtr<IAnalyticsSpan> (),const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163523"></a>

## IAnalyticsTracer::EndSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 95 · prototype

```
bool IAnalyticsTracer::EndSpan(TSharedPtr<IAnalyticsSpan>,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163524"></a>

## IAnalyticsTracer::GetCurrentSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 98 · prototype

```
TSharedPtr<IAnalyticsSpan> IAnalyticsTracer::GetCurrentSpan() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163525"></a>

## IAnalyticsTracer::GetSessionSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 101 · prototype

```
TSharedPtr<IAnalyticsSpan> IAnalyticsTracer::GetSessionSpan() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163526"></a>

## IAnalyticsTracer::GetSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 104 · prototype

```
TSharedPtr<IAnalyticsSpan> IAnalyticsTracer::GetSpan(const FName Name)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163527"></a>

## IAnalyticsTracer::StartSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 107 · function

```
TSharedPtr<IAnalyticsSpan> IAnalyticsTracer::StartSpan(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

AST · строки 107–110

```
109 Возвращает StartSpan(Name, GetCurrentSpan(), AdditionalAttributes)
```

<a id="sym-1163528"></a>

## IAnalyticsTracer::EndSpan

Source/Runtime/Analytics/Analytics/Public/Interfaces/IAnalyticsTracer.h, строка 113 · function

```
bool IAnalyticsTracer::EndSpan(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

AST · строки 113–116

```
115 Возвращает EndSpan(GetSpan(Name), AdditionalAttributes)
```

<a id="sym-1163529"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsCSV.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FAnalyticsCSV,AnalyticsCSV)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163530"></a>

## FAnalyticsCSV::StartupModule

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsCSV.cpp, строка 8 · function

```
void FAnalyticsCSV::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1163531"></a>

## FAnalyticsCSV::ShutdownModule

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsCSV.cpp, строка 12 · function

```
void FAnalyticsCSV::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1163532"></a>

## FAnalyticsCSV::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsCSV.cpp, строка 16 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsCSV::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 16–24

```
18 Если (GetConfigValue.IsBound())
20   Возвращает MakeShared<FAnalyticsProviderCSV>(GetConfigValue)
23 Возвращает nullptr
```

<a id="sym-1163533"></a>

## FAnalyticsProviderCSV::FAnalyticsProviderCSV

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 10 · function

```
FAnalyticsProviderCSV::FAnalyticsProviderCSV(const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

AST · строки 10–33

```
12 Записывает в FolderPath значение GetConfigValue.Execute(TEXT("FolderPath"), true)
14 Если (FolderPath.IsEmpty())
17   Записывает в FolderPath значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_TELEMETRY_DIR"))
19   Если (FolderPath.IsEmpty())
22     Записывает в FolderPath значение FPaths::ProjectSavedDir() / TEXT("Telemetry")
26 Если (FolderPath.IsEmpty()==false)
28   Если (IFileManager::Get().MakeDirectory(*FolderPath, true))
30     Записывает в WriterPipe значение MakeUnique<UE::Tasks::FPipe>(TEXT("FAnalyticsProviderCSV_Writer"))
```

<a id="sym-1163534"></a>

## FAnalyticsProviderCSV::~FAnalyticsProviderCSV

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 35 · function

```
FAnalyticsProviderCSV::~FAnalyticsProviderCSV()
```

AST · строки 35–58

```
38 Если (WriterPipe.IsValid())
40   Вызывает WriterPipe->WaitUntilEmpty()
41   Вызывает WriterPipe.Reset()
45 Цикл — for (TArchives::TConstIterator it(Archives); it; ++it)
47   Объявляет — TSharedPtr<FArchive> Archive = (*it).Value;
49   Если (Archive.IsValid())
51     Вызывает Archive->Flush()
52     Вызывает Archive->Close()
53     Вызывает Archive.Reset()
57 Вызывает Archives.Reset()
```

<a id="sym-1163535"></a>

## FAnalyticsProviderCSV::SetSessionID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 60 · function

```
bool FAnalyticsProviderCSV::SetSessionID(const FString & InSessionID)
```

AST · строки 60–64

```
62 Записывает в SessionID значение InSessionID
63 Возвращает true
```

<a id="sym-1163536"></a>

## FAnalyticsProviderCSV::GetSessionID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 66 · function

```
FString FAnalyticsProviderCSV::GetSessionID() const
```

AST · строки 66–69

```
68 Возвращает SessionID
```

<a id="sym-1163537"></a>

## FAnalyticsProviderCSV::SetUserID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 71 · function

```
void FAnalyticsProviderCSV::SetUserID(const FString & InUserID)
```

Выполняет присваивание UserID из InUserID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–75

```
73 Записывает в UserID значение InUserID
```

<a id="sym-1163538"></a>

## FAnalyticsProviderCSV::GetUserID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 77 · function

```
FString FAnalyticsProviderCSV::GetUserID() const
```

AST · строки 77–80

```
79 Возвращает UserID
```

<a id="sym-1163539"></a>

## FAnalyticsProviderCSV::FlushEvents

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 82 · function

```
void FAnalyticsProviderCSV::FlushEvents()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1163540"></a>

## FAnalyticsProviderCSV::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 86 · function

```
void FAnalyticsProviderCSV::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Выполняет присваивание DefaultEventAttributes из Attributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в DefaultEventAttributes значение Attributes
```

<a id="sym-1163541"></a>

## FAnalyticsProviderCSV::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 91 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderCSV::GetDefaultEventAttributesSafe() const
```

AST · строки 91–94

```
93 Возвращает DefaultEventAttributes
```

<a id="sym-1163542"></a>

## FAnalyticsProviderCSV::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 96 · function

```
int32 FAnalyticsProviderCSV::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-1163543"></a>

## FAnalyticsProviderCSV::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 101 · function

```
FAnalyticsEventAttribute FAnalyticsProviderCSV::GetDefaultEventAttribute(int AttributeIndex) const
```

AST · строки 101–104

```
103 Возвращает ( AttributeIndex>=0 && AttributeIndex<DefaultEventAttributes.Num() )? DefaultEventAttributes[AttributeIndex]: FAnalyticsEventAttribute()
```

<a id="sym-1163544"></a>

## FAnalyticsProviderCSV::StartSession

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 106 · function

```
bool FAnalyticsProviderCSV::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 106–113

```
108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderCSV::StartSession)
110 Вызывает RecordEvent(TEXT("StartSession"), Attributes)
112 Возвращает true
```

<a id="sym-1163545"></a>

## FAnalyticsProviderCSV::EndSession

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 115 · function

```
void FAnalyticsProviderCSV::EndSession()
```

AST · строки 115–141

```
117 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderCSV::EndSession)
119 Вызывает RecordEvent(TEXT("EndSession"))
122 Если (WriterPipe.IsValid())
124   Вызывает WriterPipe->WaitUntilEmpty()
128 Цикл — for (TArchives::TConstIterator it(Archives); it; ++it)
130   Объявляет — TSharedPtr<FArchive> Archive = (*it).Value;
132   Если (Archive.IsValid())
134     Вызывает Archive->Flush()
135     Вызывает Archive->Close()
136     Вызывает Archive.Reset()
140 Вызывает Archives.Reset()
```

<a id="sym-1163546"></a>

## FAnalyticsProviderCSV::RecordEvent

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 143 · function

```
void FAnalyticsProviderCSV::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 143–244

```
145 Если (WriterPipe.IsValid() && FolderPath.IsEmpty()==false && EventName.IsEmpty()==false )
148   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes(Attributes);
150   Если (DefaultEventAttributes.Num())
153     Вызывает EventAttributes.Append(DefaultEventAttributes)
156   Объявляет — TSharedPtr<FArchive> Archive;
160   Если ( Archives.Find(EventName) == nullptr )
162     Если (Archives.Num() >= MaxEvents)
165       Завершает вызов без значения
167     Иначе
170       Объявляет — FString FilePath = FolderPath / FPaths::MakeValidFileName(EventName) + TEXT(".csv");
173       Записывает в Archive значение TSharedPtr<FArchive>(IFileManager::Get().CreateFileWriter(*FilePath, FILEWRITE_EvenIfReadOnly))
175       Если (Archive.IsValid())
178         Вызывает Archives.Emplace(EventName, Archive)
181         Объявляет — TStringBuilder<1024> StringBuilder;
183         Объявляет — int32 Column = 0;
184         Перебор — for (const FAnalyticsEventAttribute& Attribute : EventAttributes)
186           Если (Column == 0)
188             Вызывает StringBuilder.Appendf(TEXT("%s"), *Attribute.GetName())
190           Иначе
192             Вызывает StringBuilder.Appendf(TEXT(",%s"), *Attribute.GetName())
195           Операция — Column++
198         Объявляет — FString OutputString = StringBuilder.ToString();
200         Вызывает WriterPipe->Launch(TEXT("FAnalyticsProviderCSV_WriteJob"), [Archive, OutputString = MoveTemp(OutputString)]() { Archive->Logf(TEXT("%s"), *OutputString); Archive->Flush(); })
208   Иначе
211     Записывает в Archive значение Archives[EventName]
214   Если (Archive.IsValid())
217     Объявляет — TStringBuilder<1024> StringBuilder;
219     Объявляет — int32 Column = 0;
220     Перебор — for (const FAnalyticsEventAttribute& Attribute : EventAttributes)
222       Если (Column == 0)
224         Вызывает StringBuilder.Appendf(TEXT("%s"), *Attribute.GetValue())
226       Иначе
228         Вызывает StringBuilder.Appendf(TEXT(",%s"), *Attribute.GetValue())
231       Операция — Column++
234     Объявляет — FString OutputString = StringBuilder.ToString();
236     Вызывает WriterPipe->Launch(TEXT("FAnalyticsProviderCSV_WriteJob"), [Archive, OutputString = MoveTemp(OutputString)]() { Archive->Logf(TEXT("%s"), *OutputString); Archive->Flush(); })
```

<a id="sym-1163547"></a>

## FAnalyticsProviderCSV::RecordEvent::__anon10d693ec0102

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 201 · function

```
FAnalyticsProviderCSV::RecordEvent::__anon10d693ec0102()
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [Archive, OutputString = MoveTemp(OutputString)]
202 Вызывает Archive->Logf(TEXT("%s"), *OutputString)
203 Вызывает Archive->Flush()
```

<a id="sym-1163548"></a>

## FAnalyticsProviderCSV::RecordEvent::__anon10d693ec0202

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.cpp, строка 237 · function

```
FAnalyticsProviderCSV::RecordEvent::__anon10d693ec0202()
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — [Archive, OutputString = MoveTemp(OutputString)]
238 Вызывает Archive->Logf(TEXT("%s"), *OutputString)
239 Вызывает Archive->Flush()
```

<a id="sym-1163549"></a>

## FAnalyticsProviderCSV::FAnalyticsProviderCSV

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 20 · prototype

```
FAnalyticsProviderCSV::FAnalyticsProviderCSV(const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163533)

<a id="sym-1163550"></a>

## FAnalyticsProviderCSV::~FAnalyticsProviderCSV

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 21 · prototype

```
FAnalyticsProviderCSV::~FAnalyticsProviderCSV()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163534)

<a id="sym-1163551"></a>

## FAnalyticsProviderCSV::StartSession

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 23 · prototype

```
bool FAnalyticsProviderCSV::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163544)

<a id="sym-1163552"></a>

## FAnalyticsProviderCSV::EndSession

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 24 · prototype

```
void FAnalyticsProviderCSV::EndSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163545)

<a id="sym-1163553"></a>

## FAnalyticsProviderCSV::FlushEvents

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 26 · prototype

```
void FAnalyticsProviderCSV::FlushEvents()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163539)

<a id="sym-1163554"></a>

## FAnalyticsProviderCSV::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 28 · prototype

```
void FAnalyticsProviderCSV::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163540)

<a id="sym-1163555"></a>

## FAnalyticsProviderCSV::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 29 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderCSV::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163541)

<a id="sym-1163556"></a>

## FAnalyticsProviderCSV::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 30 · prototype

```
int32 FAnalyticsProviderCSV::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163542)

<a id="sym-1163557"></a>

## FAnalyticsProviderCSV::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 31 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderCSV::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163543)

<a id="sym-1163558"></a>

## FAnalyticsProviderCSV::SetSessionID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 32 · prototype

```
bool FAnalyticsProviderCSV::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163535)

<a id="sym-1163559"></a>

## FAnalyticsProviderCSV::SetUserID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 33 · prototype

```
void FAnalyticsProviderCSV::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163537)

<a id="sym-1163560"></a>

## FAnalyticsProviderCSV::GetSessionID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 35 · prototype

```
FString FAnalyticsProviderCSV::GetSessionID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163536)

<a id="sym-1163561"></a>

## FAnalyticsProviderCSV::GetUserID

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 36 · prototype

```
FString FAnalyticsProviderCSV::GetUserID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163538)

<a id="sym-1163562"></a>

## FAnalyticsProviderCSV::RecordEvent

Source/Runtime/Analytics/AnalyticsCSV/Private/AnalyticsProviderCSV.h, строка 38 · prototype

```
void FAnalyticsProviderCSV::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163546)

<a id="sym-1163563"></a>

## FAnalyticsCSV::Get

Source/Runtime/Analytics/AnalyticsCSV/Public/AnalyticsCSV.h, строка 32 · function

```
FAnalyticsCSV & FAnalyticsCSV::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsCSV >( "AnalyticsCSV" )
```

<a id="sym-1163564"></a>

## FAnalyticsCSV::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsCSV/Public/AnalyticsCSV.h, строка 40 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsCSV::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163532)

Комментарий исходника

```
IAnalyticsProviderModule interface.
```

<a id="sym-1163565"></a>

## FAnalyticsCSV::StartupModule

Source/Runtime/Analytics/AnalyticsCSV/Public/AnalyticsCSV.h, строка 43 · prototype

```
void FAnalyticsCSV::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163530)

<a id="sym-1163566"></a>

## FAnalyticsCSV::ShutdownModule

Source/Runtime/Analytics/AnalyticsCSV/Public/AnalyticsCSV.h, строка 44 · prototype

```
void FAnalyticsCSV::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163531)

<a id="sym-1163567"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsET.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FAnalyticsET,AnalyticsET)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163568"></a>

## FAnalyticsET::StartupModule

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsET.cpp, строка 14 · function

```
void FAnalyticsET::StartupModule()
```

AST · строки 14–19

```
17 Вызывает FModuleManager::LoadModuleChecked<FHttpModule>("HTTP")
18 Вызывает FAnalyticsProviderETEventCache::OnStartupModule()
```

<a id="sym-1163569"></a>

## FAnalyticsET::ShutdownModule

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsET.cpp, строка 21 · function

```
void FAnalyticsET::ShutdownModule()
```

AST · строки 21–26

```
23 Ветка препроцессора — #if ANALYTICS_PERF_TRACKING_ENABLED
24   Вызывает TearDownAnalyticsPerfTracker()
```

<a id="sym-1163570"></a>

## FAnalyticsET::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsET.cpp, строка 28 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsET::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

Возвращает результат CreateAnalyticsProviderET с аргументами GetConfigValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает CreateAnalyticsProviderET(GetConfigValue)
```

<a id="sym-1163571"></a>

## FAnalyticsET::CreateAnalyticsProviderET

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsET.cpp, строка 33 · function

```
TSharedPtr<IAnalyticsProviderET> FAnalyticsET::CreateAnalyticsProviderET(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 33–67

```
35 Ветка препроцессора — #ifdef DISABLE_ANALYTICS_PROVIDER
36   Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider is disabled in this configuration")
37   Возвращает NULL
38   Ветка препроцессора — #else
39     Если (GetConfigValue.IsBound())
41       Объявляет — Config ConfigValues;
42       Записывает в ConfigValues.APIKeyET значение GetConfigValue.Execute(Config::GetKeyNameForAPIKey(), true)
43       Записывает в ConfigValues.APIServerET значение GetConfigValue.Execute(Config::GetKeyNameForAPIServer(), true)
44       Записывает в ConfigValues.APIEndpointET значение GetConfigValue.Execute(Config::GetKeyNameForAPIEndpoint(), true)
45       Записывает в ConfigValues.AppVersionET значение GetConfigValue.Execute(Config::GetKeyNameForAppVersion(), false)
46       Записывает в ConfigValues.UseLegacyProtocol значение FCString::ToBool(*GetConfigValue.Execute(Config::GetKeyNameForUseLegacyProtocol(), false))
47       Записывает в ConfigValues.APIUnixSocketPathET значение GetConfigValue.Execute(Config::GetKeyNameForAPIUnixSocketPath(), false)
49       Если (ConfigValues.AppVersionET.IsEmpty())
51         Записывает в ConfigValues.AppVersionET значение FEngineVersion::Current().ToString()
54       Если (!ConfigValues.UseLegacyProtocol)
56         Записывает в ConfigValues.AppEnvironment значение GetConfigValue.Execute(Config::GetKeyNameForAppEnvironment(), true)
57         Записывает в ConfigValues.UploadType значение GetConfigValue.Execute(Config::GetKeyNameForUploadType(), true)
59       Возвращает CreateAnalyticsProvider(ConfigValues)
61     Иначе
63       Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider called with an unbound delegate")
65     Возвращает NULL
```

<a id="sym-1163572"></a>

## FAnalyticsFlowTracker::SetProvider

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 6 · function

```
void FAnalyticsFlowTracker::SetProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

Выполняет присваивание AnalyticsProvider из InProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6–9

```
8 Записывает в AnalyticsProvider значение InProvider
```

<a id="sym-1163573"></a>

## FAnalyticsFlowTracker::StartSession

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 11 · function

```
void FAnalyticsFlowTracker::StartSession()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1163574"></a>

## FAnalyticsFlowTracker::EndSession

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 15 · function

```
void FAnalyticsFlowTracker::EndSession()
```

AST · строки 15–30

```
17 Объявляет — FScopeLock ScopeLock(&CriticalSection);
20 Цикл с условием — while (FlowDataStack.Num())
23   Вызывает EndFlowInternal(FlowDataStack.Last(), false)
26 Вызывает ensure(FlowDataRegistry.IsEmpty())
27 Вызывает ensure(FlowGuidRegistry.IsEmpty())
29 Вызывает AnalyticsProvider.Reset()
```

<a id="sym-1163575"></a>

## FAnalyticsFlowTracker::StartFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 32 · function

```
FGuid FAnalyticsFlowTracker::StartFlow(const FName & NewFlowName)
```

AST · строки 32–54

```
34 Объявляет — FScopeLock ScopeLock(&CriticalSection);
35 Вызывает TRACE_BEGIN_REGION(*NewFlowName.ToString())
38 Объявляет — FGuid NewFlowGuid = FGuid::NewGuid();
39 Вызывает ensureMsgf(FlowDataRegistry.Find(NewFlowGuid) == nullptr, TEXT("Could not generate a unique flow guid."))
41 Объявляет — FFlowData FlowData;
43 Записывает в FlowData.StartTime значение FDateTime::UtcNow()
44 Записывает в FlowData.FlowName значение NewFlowName
45 Записывает в FlowData.FlowGuid значение NewFlowGuid
46 Записывает в FlowData.ThreadId значение FPlatformTLS::GetCurrentThreadId()
49 Вызывает FlowGuidRegistry.Add(NewFlowName, NewFlowGuid)
50 Вызывает FlowDataRegistry.Add(NewFlowGuid, FlowData)
51 Вызывает FlowDataStack.Add(NewFlowGuid)
53 Возвращает NewFlowGuid
```

<a id="sym-1163576"></a>

## FAnalyticsFlowTracker::StartSubFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 56 · function

```
FGuid FAnalyticsFlowTracker::StartSubFlow(const FName & NewSubFlowName)
```

AST · строки 56–66

```
58 Объявляет — FScopeLock ScopeLock(&CriticalSection);
60 Если (FlowDataStack.Num()>0)
62   Возвращает StartSubFlowInternal(NewSubFlowName, FlowDataStack.Last(0))
65 Возвращает FGuid()
```

<a id="sym-1163577"></a>

## FAnalyticsFlowTracker::StartSubFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 68 · function

```
FGuid FAnalyticsFlowTracker::StartSubFlow(const FName & NewSubFlowName,const FGuid & FlowGuid)
```

AST · строки 68–72

```
70 Объявляет — FScopeLock ScopeLock(&CriticalSection);
71 Возвращает StartSubFlowInternal(NewSubFlowName, FlowGuid)
```

<a id="sym-1163578"></a>

## FAnalyticsFlowTracker::StartSubFlowInternal

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 74 · function

```
FGuid FAnalyticsFlowTracker::StartSubFlowInternal(const FName & NewSubFlowName,const FGuid & FlowGuid)
```

AST · строки 74–112

```
76 Объявляет — FFlowData* FlowData = FlowDataRegistry.Find(FlowGuid);
78 Если (ensureMsgf(FlowData, TEXT("SubFlow started outside of a valid flow scope")))
80   Вызывает TRACE_BEGIN_REGION(*NewSubFlowName.ToString())
83   Объявляет — FGuid NewSubFlowGuid = FGuid::NewGuid();
84   Вызывает ensureMsgf(SubFlowDataRegistry.Find(NewSubFlowGuid) == nullptr, TEXT("Could not generate a unique SubFlow guid."))
87   Вызывает SubFlowGuidRegistry.Add(NewSubFlowName, NewSubFlowGuid)
89   Объявляет — FSubFlowData NewSubFlow;
91   Записывает в NewSubFlow.SubFlowGuid значение NewSubFlowGuid
92   Записывает в NewSubFlow.SubFlowName значение NewSubFlowName
93   Записывает в NewSubFlow.StartTime значение FDateTime::UtcNow()
94   Записывает в NewSubFlow.EndTime значение 0
95   Записывает в NewSubFlow.ScopeDepth значение FlowData->SubFlowDataStack.Num()
96   Записывает в NewSubFlow.ThreadId значение FPlatformTLS::GetCurrentThreadId()
99   Записывает в NewSubFlow.FlowGuid значение FlowData->FlowGuid
100   Записывает в NewSubFlow.FlowName значение FlowData->FlowName
101   Вызывает FlowData->SubFlowDataArray.Add(NewSubFlowGuid)
102   Вызывает FlowData->SubFlowDataStack.Add(NewSubFlowGuid)
105   Вызывает SubFlowGuidRegistry.Add(NewSubFlowName, NewSubFlowGuid)
106   Вызывает SubFlowDataRegistry.Add(NewSubFlowGuid, NewSubFlow)
108   Возвращает NewSubFlowGuid
111 Возвращает FGuid()
```

<a id="sym-1163579"></a>

## FAnalyticsFlowTracker::EndSubFlowInternal

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 114 · function

```
bool FAnalyticsFlowTracker::EndSubFlowInternal(const FGuid & SubFlowGuid,bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 114–173

```
116 Если (SubFlowGuid.IsValid() == false)
117   Возвращает false
119 Объявляет — FSubFlowData* SubFlowData = SubFlowDataRegistry.Find(SubFlowGuid);
121 Если (SubFlowData == nullptr)
122   Возвращает false
124 Объявляет — const FGuid FlowGuid = SubFlowData->FlowGuid;
126 Если (SubFlowData->EndTime<SubFlowData->StartTime)
129   Записывает в SubFlowData->EndTime значение FDateTime::UtcNow()
130   Записывает в SubFlowData->bSuccess значение bSuccess
132   Объявляет — const FTimespan TimeTaken = SubFlowData->EndTime - SubFlowData->StartTime;
133   Записывает в SubFlowData->TimeInSeconds значение TimeTaken.GetTotalSeconds()
134   Записывает в SubFlowData->AdditionalEventAttributes значение AdditionalAttributes
136   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = AdditionalAttributes;
138   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SchemaVersion"), SubFlowSchemaVersion))
139   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SubFlowGUID"), *SubFlowData->SubFlowGuid.ToString()))
140   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SubFlowName"), *SubFlowData->SubFlowName.ToString()))
141   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FlowGUID"), SubFlowData->FlowGuid.ToString()))
142   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FlowName"), *SubFlowData->FlowName.ToString()))
143   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ThreadId"), SubFlowData->ThreadId))
144   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("StartUTC"), SubFlowData->StartTime.ToUnixTimestampDecimal()))
145   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeInSec"), SubFlowData->TimeInSeconds))
146   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Success"), SubFlowData->bSuccess))
148   Если (AnalyticsProvider.IsValid())
150     Вызывает AnalyticsProvider->RecordEvent(SubFlowEventName, EventAttributes)
153   Вызывает TRACE_END_REGION(*SubFlowData->SubFlowName.ToString())
155   Объявляет — FFlowData* FlowData = FlowDataRegistry.Find(FlowGuid);
157   Если (ensureMsgf(FlowData, TEXT("A sub flow does not belong to a valid flow.")))
160     Цикл — for (int32 index = FlowData->SubFlowDataStack.Num() - 1; index >= 0; index--)
162       Если (FlowData->SubFlowDataStack[index] == SubFlowGuid)
165         Вызывает FlowData->SubFlowDataStack.RemoveAt(index)
166         Выходит из ближайшего цикла или switch — break;
172 Возвращает true
```

<a id="sym-1163580"></a>

## FAnalyticsFlowTracker::EndSubFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 175 · function

```
bool FAnalyticsFlowTracker::EndSubFlow(const FGuid & SubFlowGuid,bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 175–184

```
177 Объявляет — FScopeLock ScopeLock(&CriticalSection);
178 Если (SubFlowGuid.IsValid())
180   Возвращает EndSubFlowInternal(SubFlowGuid, bSuccess, AdditionalAttributes)
183 Возвращает false
```

<a id="sym-1163581"></a>

## FAnalyticsFlowTracker::EndSubFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 186 · function

```
bool FAnalyticsFlowTracker::EndSubFlow(const FName & SubFlowName,bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 186–196

```
188 Объявляет — FScopeLock ScopeLock(&CriticalSection);
189 Объявляет — FGuid* SubFlowGuid = SubFlowGuidRegistry.Find(SubFlowName);
190 Если (SubFlowGuid)
192   Возвращает EndSubFlowInternal(*SubFlowGuid, bSuccess, AdditionalAttributes)
195 Возвращает false
```

<a id="sym-1163582"></a>

## AggregateAttributes

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 198 · function

```
void AggregateAttributes(TArray<FAnalyticsEventAttribute> & AggregatedAttibutes,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 198–223

```
201 Перебор — for (const FAnalyticsEventAttribute& Attribute : Attributes)
203   Объявляет — bool AttributeWasFound=false;
205   Перебор — for (FAnalyticsEventAttribute& AggregatedAttribute : AggregatedAttibutes )
207     Если (Attribute.GetName() == AggregatedAttribute.GetName())
209       Обновляет AggregatedAttribute операцией += с Attribute
212       Записывает в AttributeWasFound значение true
213       Выходит из ближайшего цикла или switch — break;
217   Если (AttributeWasFound == false)
220     Вызывает AggregatedAttibutes.Add(Attribute)
```

<a id="sym-1163583"></a>

## FAnalyticsFlowTracker::EndFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 225 · function

```
bool FAnalyticsFlowTracker::EndFlow(const FName & FlowName,bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 225–234

```
227 Объявляет — FScopeLock ScopeLock(&CriticalSection);
228 Если (FGuid* FlowGuid = FlowGuidRegistry.Find(FlowName))
230   Возвращает EndFlowInternal(*FlowGuid, bSuccess, AdditionalAttributes)
233 Возвращает false
```

<a id="sym-1163584"></a>

## FAnalyticsFlowTracker::EndFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 236 · function

```
bool FAnalyticsFlowTracker::EndFlow(bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 236–246

```
238 Объявляет — FScopeLock ScopeLock(&CriticalSection);
240 Если (FlowDataStack.IsEmpty() == false)
242   Возвращает EndFlowInternal(FlowDataStack.Last(0), bSuccess, AdditionalAttributes)
245 Возвращает false
```

<a id="sym-1163585"></a>

## FAnalyticsFlowTracker::EndFlow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 248 · function

```
bool FAnalyticsFlowTracker::EndFlow(const FGuid & FlowGuid,bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 248–252

```
250 Объявляет — FScopeLock ScopeLock(&CriticalSection);
251 Возвращает EndFlowInternal(FlowGuid, bSuccess, AdditionalAttributes)
```

<a id="sym-1163586"></a>

## FAnalyticsFlowTracker::EndFlowInternal

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsFlowTracker.cpp, строка 254 · function

```
bool FAnalyticsFlowTracker::EndFlowInternal(const FGuid & FlowGuid,bool bSuccess,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 254–332

```
256 Если (FlowGuid.IsValid() == false)
257   Возвращает false
259 Объявляет — FFlowData* FlowData = FlowDataRegistry.Find(FlowGuid);
261 Если (FlowData == nullptr)
262   Возвращает false
264 Записывает в FlowData->EndTime значение FDateTime::UtcNow()
265 Объявляет — const FTimespan WallTime = FlowData->EndTime - FlowData->StartTime;
266 Записывает в FlowData->TimeInSeconds значение WallTime.GetTotalSeconds()
268 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = AdditionalAttributes;
269 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SchemaVersion"), FlowSchemaVersion))
270 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FlowGUID"), FlowData->FlowGuid.ToString()))
271 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FlowName"), FlowData->FlowName.ToString()))
272 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ThreadId"), FlowData->ThreadId))
273 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("StartUTC"), FlowData->StartTime.ToUnixTimestampDecimal()))
274 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Success"), bSuccess))
275 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("WallTimeInSec"), FlowData->TimeInSeconds))
277 Объявляет — double TotalTimeInSeconds = 0;
279 Перебор — for (FGuid SubFlowGuid : FlowData->SubFlowDataArray)
281   Вызывает EndSubFlowInternal(SubFlowGuid)
283   Объявляет — FSubFlowData* SubFlowData = SubFlowDataRegistry.Find(SubFlowGuid);
285   Если (ensureMsgf(SubFlowData, TEXT("SubFlow does not exist.")))
288     Вызывает AggregateAttributes(EventAttributes, SubFlowData->AdditionalEventAttributes)
289     Обновляет TotalTimeInSeconds операцией += с SubFlowData->TimeInSeconds
293 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TotalTimeInSec"), TotalTimeInSeconds))
295 Если (AnalyticsProvider.IsValid())
297   Вызывает AnalyticsProvider->RecordEvent(FlowEventName, EventAttributes)
298   Вызывает AnalyticsProvider->FlushEvents()
301 Вызывает TRACE_END_REGION(*FlowData->FlowName.ToString())
304 Перебор — for (FGuid SubFlowGuid : FlowData->SubFlowDataArray)
306   Объявляет — FSubFlowData* SubFlowData = SubFlowDataRegistry.Find(SubFlowGuid);
308   Если (ensureMsgf(SubFlowData, TEXT("SubFlow does not exist.")))
311     Вызывает SubFlowDataRegistry.Remove(SubFlowGuid)
312     Вызывает SubFlowGuidRegistry.Remove(SubFlowData->SubFlowName)
317 Вызывает FlowDataRegistry.Remove(FlowData->FlowGuid)
318 Вызывает FlowGuidRegistry.Remove(FlowData->FlowName)
321 Цикл — for (int32 index = FlowDataStack.Num() - 1; index >= 0; index--)
323   Если (FlowDataStack[index] == FlowGuid)
326     Вызывает FlowDataStack.RemoveAt(index)
327     Выходит из ближайшего цикла или switch — break;
331 Возвращает true
```

<a id="sym-1163587"></a>

## FAnalyticsPerfTracker::FAnalyticsPerfTracker

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 11 · function

```
FAnalyticsPerfTracker::FAnalyticsPerfTracker()
```

AST · строки 11–22

```
13 Записывает в bEnabled значение FParse::Param(FCommandLine::Get(), TEXT("ANALYTICSTRACKPERF"))
14 Если (bEnabled)
16   Вызывает LogFile.SetSuppressEventTag(true)
17   Вызывает LogFile.Serialize(TEXT("Date,CL,RunID,Time,WindowSeconds,ProfiledSeconds,Frames,Flushes,Events,Bytes,FrameCounter"), ELogVerbosity::Log, FName())
18   Записывает в LastSubmitTime значение StartTime
19   Записывает в StartDate значение FDateTime::UtcNow().ToIso8601()
20   Записывает в CL значение LexToString(FEngineVersion::Current().GetChangelist())
```

<a id="sym-1163588"></a>

## FAnalyticsPerfTracker::RecordFlush

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 24 · function

```
void FAnalyticsPerfTracker::RecordFlush(uint64 Bytes,uint64 NumEvents,double TimeSec)
```

AST · строки 24–33

```
26 Если (bEnabled)
28   Операция — ++FlushesThisWindow
29   Обновляет BytesThisWindow операцией += с Bytes
30   Обновляет NumEventsThisWindow операцией += с NumEvents
31   Обновляет TimeThisWindow операцией += с TimeSec
```

<a id="sym-1163589"></a>

## FAnalyticsPerfTracker::IsEnabled

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 35 · function

```
bool FAnalyticsPerfTracker::IsEnabled() const
```

AST · строки 35–38

```
37 Возвращает bEnabled
```

<a id="sym-1163590"></a>

## FAnalyticsPerfTracker::SetRunID

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 40 · function

```
void FAnalyticsPerfTracker::SetRunID(const FString & InRunID)
```

AST · строки 40–47

```
42 Если (bEnabled)
44   Записывает в RunID значение InRunID
45   Записывает в StartDate значение FDateTime::UtcNow().ToIso8601()
```

<a id="sym-1163591"></a>

## FAnalyticsPerfTracker::Tick

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 49 · function

```
bool FAnalyticsPerfTracker::Tick(float DeltaTime)
```

AST с фрагментами · строки 49–80

```
51 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IAnalyticsProviderET_Tick)
53 Если (bEnabled)
55   Операция — ++FramesThisWindow
56   Объявляет — double Now = FPlatformTime::Seconds();
57   Если (WindowExpired(Now))
59     Вызывает LogFile.Serialize(*FString::Printf(TEXT("%s,%s,%s,%f,%f,%f,%d,%d,%" UINT64_FMT ",%" UINT64_FMT ",%" UINT64_FMT), *StartDate, *CL, *RunID, Now - StartTime, Now - LastSubmitTime, TimeThisWindow, FramesThisWindow, FlushesThisWindow, NumEventsThisWindow, BytesThisWindow, (uint64)GFrameCounter), ELogVerbosity::Log, FName(), Now)
72     Вызывает ResetWindow(Now)
74   Возвращает true
76 Иначе
78   Возвращает false
```

<a id="sym-1163592"></a>

## FAnalyticsPerfTracker::WindowExpired

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 82 · function

```
bool FAnalyticsPerfTracker::WindowExpired(double Now)
```

AST · строки 82–85

```
84 Возвращает Now > LastSubmitTime + 60.0
```

<a id="sym-1163593"></a>

## FAnalyticsPerfTracker::ResetWindow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 87 · function

```
void FAnalyticsPerfTracker::ResetWindow(double Now)
```

AST · строки 87–95

```
89 Записывает в LastSubmitTime значение Now
90 Записывает в TimeThisWindow значение 0.0
91 Записывает в BytesThisWindow значение 0
92 Записывает в NumEventsThisWindow значение 0
93 Записывает в FlushesThisWindow значение 0
94 Записывает в FramesThisWindow значение 0
```

<a id="sym-1163594"></a>

## SetAnayticsETPerfTrackingRunID

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 97 · function

```
void SetAnayticsETPerfTrackingRunID(const FString & RunID)
```

AST · строки 97–100

```
99 Вызывает GetAnalyticsPerfTracker().SetRunID(RunID)
```

<a id="sym-1163595"></a>

## GetAnalyticsPerfTracker

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 102 · function

```
FAnalyticsPerfTracker & GetAnalyticsPerfTracker()
```

Границы Ctags · строки 102–105

```
104 Возвращает TLazySingleton<FAnalyticsPerfTracker>::Get()
```

<a id="sym-1163596"></a>

## TearDownAnalyticsPerfTracker

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.cpp, строка 107 · function

```
void TearDownAnalyticsPerfTracker()
```

AST · строки 107–110

```
109 Вызывает TLazySingleton<FAnalyticsPerfTracker>::TearDown()
```

<a id="sym-1163597"></a>

## FAnalyticsPerfTracker::FAnalyticsPerfTracker

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 21 · prototype

```
FAnalyticsPerfTracker::FAnalyticsPerfTracker()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163587)

<a id="sym-1163598"></a>

## FAnalyticsPerfTracker::RecordFlush

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 24 · prototype

```
void FAnalyticsPerfTracker::RecordFlush(uint64 Bytes,uint64 NumEvents,double TimeSec)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163588)

Комментарий исходника

```
Called once per flush
```

<a id="sym-1163599"></a>

## FAnalyticsPerfTracker::IsEnabled

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 26 · prototype

```
bool FAnalyticsPerfTracker::IsEnabled() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163589)

<a id="sym-1163600"></a>

## FAnalyticsPerfTracker::SetRunID

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 28 · prototype

```
void FAnalyticsPerfTracker::SetRunID(const FString & InRunID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163590)

<a id="sym-1163601"></a>

## FAnalyticsPerfTracker::Tick

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 32 · prototype

```
bool FAnalyticsPerfTracker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163591)

Комментарий исходника

```
Check to see if we need to log another window of time.
```

<a id="sym-1163602"></a>

## FAnalyticsPerfTracker::WindowExpired

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 35 · prototype

```
bool FAnalyticsPerfTracker::WindowExpired(double Now)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163592)

Комментарий исходника

```
Helper to reset our window in Tick.
```

<a id="sym-1163603"></a>

## FAnalyticsPerfTracker::ResetWindow

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 38 · prototype

```
void FAnalyticsPerfTracker::ResetWindow(double Now)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163593)

Комментарий исходника

```
Helper to reset our window in Tick.
```

<a id="sym-1163604"></a>

## SetAnayticsETPerfTrackingRunID

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 59 · prototype

```
void SetAnayticsETPerfTrackingRunID(const FString & RunID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163594)

Комментарий исходника

```
Used to set the RunID between matches in game code. Must be carefully called only in situations where ANALYTICS_PERF_TRACKING_ENABLED = 1
```

<a id="sym-1163605"></a>

## GetAnalyticsPerfTracker

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 62 · prototype

```
FAnalyticsPerfTracker & GetAnalyticsPerfTracker()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163595)

Комментарий исходника

```
Used to get the analytics perf tracker singleton
```

<a id="sym-1163606"></a>

## TearDownAnalyticsPerfTracker

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsPerfTracker.h, строка 65 · prototype

```
void TearDownAnalyticsPerfTracker()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163596)

Комментарий исходника

```
Used to tear down the analytics perf tracker singleton
```

<a id="sym-1163607"></a>

## EventCacheStatic::ComputeAttributeSize

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 35 · function

```
int EventCacheStatic::ComputeAttributeSize(const FAnalyticsEventAttribute & Attribute)
```

AST · строки 35–40

```
37 Возвращает // "              Name             " : Value , (maybequoted) 1 + Attribute.GetName().Len() + 1 + 1 + Attribute.GetValue().Len() + 1 + (Attribute.IsJsonFragment() ? 0 : 2)
```

<a id="sym-1163608"></a>

## EventCacheStatic::ComputeAttributeSize

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 42 · function

```
int EventCacheStatic::ComputeAttributeSize(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 42–45

```
44 Возвращает Algo::Accumulate(Attributes, 0, [](int Accum, const FAnalyticsEventAttribute& Attr) { return Accum + EventCacheStatic::ComputeAttributeSize(Attr); })
```

<a id="sym-1163609"></a>

## EventCacheStatic::ComputeAttributeSize::__anon89cf6bbc0102

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 44 · function

```
EventCacheStatic::ComputeAttributeSize::__anon89cf6bbc0102(int Accum, const FAnalyticsEventAttribute& Attr)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает Accum + EventCacheStatic::ComputeAttributeSize(Attr)
```

<a id="sym-1163610"></a>

## EventCacheStatic::ComputeEventSize

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 47 · function

```
int EventCacheStatic::ComputeEventSize(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes,int CurrentDefaultAttributeSizeEstimate)
```

AST · строки 47–64

```
49 Возвращает // "{EventName":"   EVENT_NAME     ", 14 + EventName.Len() + 2 // "DateOffset":"+00:00:00.000", + 29 // ATTRIBUTES_SIZE + CurrentDefaultAttributeSizeEstimate // ATTRIBUTES_SIZE + ComputeAttributeSize(Attributes) // Last attribute will not have a comma, so subtract that off the estimate. - 1 // "}," +2
```

<a id="sym-1163611"></a>

## EventCacheStatic::AppendString

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 79 · function

```
void EventCacheStatic::AppendString(TArray<uint8> & UTF8Stream,const ANSICHAR * UTF8Chars,int32 CharCount)
```

AST · строки 79–82

```
81 Вызывает UTF8Stream.Append(reinterpret_cast<const uint8*>(UTF8Chars), CharCount)
```

<a id="sym-1163612"></a>

## EventCacheStatic::AppendString

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 93 · function

```
void EventCacheStatic::AppendString(TArray<uint8> & UTF8Stream,const TCHAR * Str,int32 Len)
```

AST · строки 93–137

```
95 Объявляет — const int32 OldLen = UTF8Stream.Num();
107 Объявляет — bool bWroteFullString = false;
108 Объявляет — float SizeMultiplier = 0.25f;
109 Цикл с условием — while (!bWroteFullString)
112   Объявляет — const int32 StrLen = Len + (int32)FMath::Max(1.f, (float)Len * SizeMultiplier);
114   Вызывает UTF8Stream.SetNumUninitialized(OldLen + StrLen, EAllowShrinking::No)
116   Если (UTF8CHAR* NewEnd = FPlatformString::Convert((UTF8CHAR*)&UTF8Stream[OldLen], StrLen, Str, Len))
119     Вызывает UTF8Stream.SetNum(OldLen + (int32)(NewEnd - (UTF8CHAR*)&UTF8Stream[OldLen]), EAllowShrinking::No)
120     Записывает в bWroteFullString значение true
122   Иначе
125     Обновляет SizeMultiplier операцией *= с 2.0f
127     Если (SizeMultiplier >= 2.0f)
129       Объявляет — const int32 ActualCharsNeeded = FPlatformString::ConvertedLength<UTF8CHAR>(Str, Len);
130       Вызывает UTF8Stream.SetNumUninitialized(OldLen + ActualCharsNeeded, EAllowShrinking::No)
132       Вызывает FPlatformString::Convert((UTF8CHAR*)&UTF8Stream[OldLen], ActualCharsNeeded, Str, Len)
133       Записывает в bWroteFullString значение true
```

<a id="sym-1163613"></a>

## EventCacheStatic::AppendString

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 140 · function

```
void EventCacheStatic::AppendString(TArray<uint8> & UTF8Stream,const FString & Str)
```

AST · строки 140–143

```
142 Вызывает AppendString(UTF8Stream, *Str, Str.Len())
```

<a id="sym-1163614"></a>

## EventCacheStatic::AppendString

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 146 · function

```
void EventCacheStatic::AppendString(TArray<uint8> & UTF8Stream,const FJsonStringBuilder & str)
```

AST · строки 146–149

```
148 Вызывает AppendString(UTF8Stream, str.GetData(), str.Len())
```

<a id="sym-1163615"></a>

## EventCacheStatic::AppendJsonString

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 152 · function

```
void EventCacheStatic::AppendJsonString(TArray<uint8> & UTF8Stream,FJsonStringBuilder & JsonStringBuilder,const FString & str,bool bIsJsonFragment)
```

AST · строки 152–169

```
154 Если (bIsJsonFragment)
157   Вызывает AppendString(UTF8Stream, str)
159 Иначе
162   Вызывает JsonStringBuilder.Reset()
164   Вызывает AppendEscapeJsonString(JsonStringBuilder, str)
166   Вызывает AppendString(UTF8Stream, JsonStringBuilder)
```

<a id="sym-1163616"></a>

## EventCacheStatic::AppendEventAttribute

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 172 · function

```
void EventCacheStatic::AppendEventAttribute(TArray<uint8> & UTF8Stream,FJsonStringBuilder & JsonStringBuilder,const FAnalyticsEventAttribute & Attr)
```

AST · строки 172–180

```
175 Вызывает UTF8Stream.Add(static_cast<uint8>(','))
176 Вызывает AppendJsonString(UTF8Stream, JsonStringBuilder, Attr.GetName(), false)
178 Вызывает UTF8Stream.Add(static_cast<uint8>(':'))
179 Вызывает AppendJsonString(UTF8Stream, JsonStringBuilder, Attr.GetValue(), Attr.IsJsonFragment())
```

<a id="sym-1163617"></a>

## EventCacheStatic::InitializePayloadBuffer

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 182 · function

```
void EventCacheStatic::InitializePayloadBuffer(TArray<uint8> & Buffer,int32 MaximumPayloadSize)
```

AST · строки 182–187

```
184 Вызывает Buffer.Reserve((int32)(MaximumPayloadSize * 1.2))
186 Вызывает AppendString(Buffer, PayloadTemplate, PayloadTemplateLength)
```

<a id="sym-1163618"></a>

## FAnalyticsProviderETEventCache::OnStartupModule

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 190 · function

```
void FAnalyticsProviderETEventCache::OnStartupModule()
```

AST · строки 190–192

```
191 Пустое тело функции.
```

<a id="sym-1163619"></a>

## FAnalyticsProviderETEventCache::FAnalyticsProviderETEventCache

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 194 · function

```
FAnalyticsProviderETEventCache::FAnalyticsProviderETEventCache(int32 InMaximumPayloadSize,int32 InPreallocatedPayloadSize)
```

AST · строки 194–216

```
195 Инициализирует — : MaximumPayloadSize(InMaximumPayloadSize) , PreallocatedPayloadSize(InPreallocatedPayloadSize)
199 Вызывает FlushQueue.Reserve(4)
201 Вызывает CachedEventEntries.Reserve(100)
203 Если (MaximumPayloadSize < 0)
206   Записывает в MaximumPayloadSize значение 100*1024
207   Вызывает GConfig->GetInt(TEXT("AnalyticsProviderETEventCache"), TEXT("MaximumPayloadSize"), MaximumPayloadSize, GEngineIni)
210 Если (PreallocatedPayloadSize < 0)
212   Записывает в PreallocatedPayloadSize значение MaximumPayloadSize
215 Вызывает EventCacheStatic::InitializePayloadBuffer(CachedEventUTF8Stream, PreallocatedPayloadSize)
```

<a id="sym-1163620"></a>

## FAnalyticsProviderETEventCache::AddToCache

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 220 · function

```
void FAnalyticsProviderETEventCache::AddToCache(FString EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 220–271

```
222 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
225 Объявляет — const int32 EventSizeEstimate = EventCacheStatic::ComputeEventSize(EventName, Attributes, CachedDefaultAttributeUTF8Stream.Num());
226 Если (CachedEventUTF8Stream.Num() + (EventSizeEstimate * 11 / 10) > MaximumPayloadSize)
228   Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "AddToCache for event (%ls) may overflow MaximumPayloadSize (%d). Payload is currently (%d) bytes, and event will use an estimated (%d) bytes. Queuing up existing payload for flush before adding this event.", *EventName, MaximumPayloadSize, CachedEventUTF8Stream.Num(), EventSizeEstimate)
229   Вызывает QueueFlush()
233 Объявляет — const int32 OldBufferSize = CachedEventUTF8Stream.Num();
234 Вызывает CachedEventUTF8Stream.Reserve(CachedEventUTF8Stream.Num() + EventSizeEstimate + 10)
237 Объявляет — EventCacheStatic::FJsonStringBuilder EscapedJsonBuffer;
240 Вызывает CachedEventUTF8Stream.SetNum(CachedEventUTF8Stream.Num() - EventCacheStatic::PayloadTrailerLength, EAllowShrinking::No)
241 Если (CachedEventEntries.Num() > 0)
244   Вызывает CachedEventUTF8Stream.Add(static_cast<uint8>(','))
247 Вызывает EventCacheStatic::AppendString(CachedEventUTF8Stream, "{\"EventName\":", 13)
249 Вызывает EventCacheStatic::AppendJsonString(CachedEventUTF8Stream, EscapedJsonBuffer, EventName, false)
251 Вызывает EventCacheStatic::AppendString(CachedEventUTF8Stream, ",\"DateOffset\":\"", 15)
253 Объявляет — const int32 DateOffsetByteOffset = CachedEventUTF8Stream.Num();
255 Вызывает EventCacheStatic::AppendString(CachedEventUTF8Stream, "+00:00:00.000\"", 14)
257 Вызывает CachedEventUTF8Stream.Append(CachedDefaultAttributeUTF8Stream)
259 Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
261   Вызывает EventCacheStatic::AppendEventAttribute(CachedEventUTF8Stream, EscapedJsonBuffer, Attr)
264 Вызывает CachedEventUTF8Stream.Add(static_cast<uint8>('}'))
266 Вызывает EventCacheStatic::AppendString(CachedEventUTF8Stream, EventCacheStatic::PayloadTrailer, EventCacheStatic::PayloadTrailerLength)
267 Объявляет — const int32 NewBufferSize = CachedEventUTF8Stream.Num();
270 Вызывает CachedEventEntries.Add(FAnalyticsEventEntry(MoveTemp(EventName), DateOffsetByteOffset, NewBufferSize - OldBufferSize))
```

<a id="sym-1163621"></a>

## FAnalyticsProviderETEventCache::AddToCache

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 273 · function

```
void FAnalyticsProviderETEventCache::AddToCache(FString EventName)
```

AST · строки 273–276

```
275 Вызывает AddToCache(MoveTemp(EventName), TArray<FAnalyticsEventAttribute>())
```

<a id="sym-1163622"></a>

## FAnalyticsProviderETEventCache::SetDefaultAttributes

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 278 · function

```
void FAnalyticsProviderETEventCache::SetDefaultAttributes(TArray<FAnalyticsEventAttribute> && DefaultAttributes)
```

AST · строки 278–296

```
280 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
283 Записывает в CachedDefaultAttributes значение MoveTemp(DefaultAttributes)
286 Объявляет — const int32 EstimatedAttributesSize = EventCacheStatic::ComputeAttributeSize(CachedDefaultAttributes) + 10;
287 Вызывает CachedDefaultAttributeUTF8Stream.Reset(EstimatedAttributesSize)
288 Если (CachedDefaultAttributes.Num() > 0)
290   Объявляет — EventCacheStatic::FJsonStringBuilder EscapedJsonBuffer;
291   Перебор — for (const FAnalyticsEventAttribute& Attr : CachedDefaultAttributes)
293     Вызывает EventCacheStatic::AppendEventAttribute(CachedDefaultAttributeUTF8Stream, EscapedJsonBuffer, Attr)
```

<a id="sym-1163623"></a>

## FAnalyticsProviderETEventCache::GetDefaultAttributes

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 298 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderETEventCache::GetDefaultAttributes() const
```

AST · строки 298–302

```
300 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
301 Возвращает CachedDefaultAttributes
```

<a id="sym-1163624"></a>

## FAnalyticsProviderETEventCache::GetDefaultAttributeCount

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 304 · function

```
int32 FAnalyticsProviderETEventCache::GetDefaultAttributeCount() const
```

AST · строки 304–308

```
306 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
307 Возвращает CachedDefaultAttributes.Num()
```

<a id="sym-1163625"></a>

## FAnalyticsProviderETEventCache::GetDefaultAttribute

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 310 · function

```
FAnalyticsEventAttribute FAnalyticsProviderETEventCache::GetDefaultAttribute(int32 AttributeIndex) const
```

AST · строки 310–314

```
312 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
313 Возвращает CachedDefaultAttributes[AttributeIndex]
```

<a id="sym-1163626"></a>

## FAnalyticsProviderETEventCache::FlushCache

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 316 · function

```
FString FAnalyticsProviderETEventCache::FlushCache(SIZE_T * OutEventCount)
```

AST · строки 316–326

```
318 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
319 Если (OutEventCount)
321   Записывает в *OutEventCount значение CachedEventEntries.Num()
323 Объявляет — TArray<uint8> Payload = FlushCacheUTF8();
324 Вызывает Payload.Add(TEXT('\0'))
325 Возвращает UTF8_TO_TCHAR(Payload.GetData())
```

<a id="sym-1163627"></a>

## FAnalyticsProviderETEventCache::FlushCacheUTF8

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 328 · function

```
TArray<uint8> FAnalyticsProviderETEventCache::FlushCacheUTF8()
```

AST · строки 328–347

```
330 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
333 Если (FlushQueue.Num() == 0 && CachedEventEntries.Num() > 0)
335   Вызывает QueueFlush()
338 Если (FlushQueue.Num() > 0)
341   Объявляет — TArray<uint8> Payload = MoveTemp(FlushQueue[0]);
342   Вызывает FlushQueue.RemoveAt(0, EAllowShrinking::No)
343   Возвращает Payload
346 Возвращает TArray<uint8>()
```

<a id="sym-1163628"></a>

## FAnalyticsProviderETEventCache::CreateImmediatePayload

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 349 · function

```
TArray<uint8> FAnalyticsProviderETEventCache::CreateImmediatePayload(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes) const
```

AST · строки 349–355

```
351 Объявляет — TSharedRef<FAnalyticsProviderETEventCache> Clone = CloneForImmediateMode();
352 Вызывает Clone->AddToCache(EventName, Attributes)
353 Возвращает Clone->FlushCacheUTF8()
```

<a id="sym-1163629"></a>

## FAnalyticsProviderETEventCache::QueueFlush

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 361 · function

```
void FAnalyticsProviderETEventCache::QueueFlush()
```

AST · строки 361–434

```
363 Объявляет — const double StartTime = FPlatformTime::Seconds();
364 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
367 Если (CachedEventEntries.Num() == 0)
369   Завершает вызов без значения
372 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
375 Перебор — for (const FAnalyticsEventEntry& Entry : CachedEventEntries)
377   Объявляет — FTimespan DateOffset = CurrentTime - Entry.TimeStamp;
379   Если (EventCacheStatic::bUseZeroDateOffset || DateOffset.GetTicks() < 0)
381     Записывает в DateOffset значение FTimespan(0)
383   Иначе
383     Если (DateOffset.GetTotalDays() > 1.0)
385       Записывает в DateOffset значение FTimespan(23, 59, 59)
389   Объявляет — ANSICHAR DateOffsetBuf[14];
390   Вызывает FCStringAnsi::Snprintf(DateOffsetBuf, 14, "+%02i:%02i:%02i.%03i", FMath::Abs(DateOffset.GetHours()), FMath::Abs(DateOffset.GetMinutes()), FMath::Abs(DateOffset.GetSeconds()), FMath::Abs(DateOffset.GetFractionMilli()))
395   Вызывает FPlatformMemory::Memcpy(&CachedEventUTF8Stream[Entry.DateOffsetByteOffset], DateOffsetBuf, UE_ARRAY_COUNT(DateOffsetBuf) - 1)
399 Объявляет — const double EndTime = FPlatformTime::Seconds();
400 Объявляет — const bool bPlayloadTooLarge = CachedEventUTF8Stream.Num() > (int32)((float)MaximumPayloadSize * EventCacheStatic::PayloadPercentageOfMaxForWarning);
401 Объявляет — const bool bTookTooLongToFlush = (EndTime - StartTime) > EventCacheStatic::PayloadFlushTimeSecForWarning;
402 Если (bPlayloadTooLarge)
405   Вызывает UE_LOGF(LogAnalytics, Warning, "EventCache payload exceeded the maximum allowed size (%.3f KB > %.3f KB), containing %d events. Listing events in the payload for investigation:", (float)CachedEventUTF8Stream.Num() / 1024.f, ((float)MaximumPayloadSize * EventCacheStatic::PayloadPercentageOfMaxForWarning) / 1024.f, CachedEventEntries.Num())
409   Перебор — for (const FAnalyticsEventEntry& Entry : CachedEventEntries)
411     Вызывает UE_LOGF(LogAnalytics, Warning, "    %ls,%d", *Entry.EventName, Entry.EventSizeChars)
418 Иначе
418   Если (bTookTooLongToFlush)
420     Вызывает UE_LOGF(LogAnalytics, Display, "EventCache took too long to flush (%.3f ms > %.3f ms). Payload size: %.3f KB, %d events. Listing events in the payload for investigation:", (EndTime - StartTime) * 1000, EventCacheStatic::PayloadFlushTimeSecForWarning * 1000, (float)CachedEventUTF8Stream.Num() / 1024.f, CachedEventEntries.Num())
423     Перебор — for (const FAnalyticsEventEntry& Entry : CachedEventEntries)
425       Вызывает UE_LOGF(LogAnalytics, Display, "    %ls,%d", *Entry.EventName, Entry.EventSizeChars)
430 Вызывает CachedEventEntries.Reset()
431 Вызывает FlushQueue.Add(MoveTemp(CachedEventUTF8Stream))
433 Вызывает EventCacheStatic::InitializePayloadBuffer(CachedEventUTF8Stream, PreallocatedPayloadSize)
```

<a id="sym-1163630"></a>

## FAnalyticsProviderETEventCache::CloneForImmediateMode

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 436 · function

```
TSharedRef<FAnalyticsProviderETEventCache> FAnalyticsProviderETEventCache::CloneForImmediateMode() const
```

AST · строки 436–443

```
440 Объявляет — TSharedRef<FAnalyticsProviderETEventCache> Copy = MakeShared<FAnalyticsProviderETEventCache>(MaximumPayloadSize, PreallocatedPayloadSize);
441 Записывает в Copy->CachedDefaultAttributeUTF8Stream значение CachedDefaultAttributeUTF8Stream
442 Возвращает Copy
```

<a id="sym-1163631"></a>

## FAnalyticsProviderETEventCache::CanFlush

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 445 · function

```
bool FAnalyticsProviderETEventCache::CanFlush() const
```

AST · строки 445–449

```
447 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
448 Возвращает CachedEventEntries.Num() > 0 || FlushQueue.Num() > 0
```

<a id="sym-1163632"></a>

## FAnalyticsProviderETEventCache::HasFlushesQueued

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 451 · function

```
bool FAnalyticsProviderETEventCache::HasFlushesQueued() const
```

AST · строки 451–454

```
453 Возвращает FlushQueue.Num() > 0
```

<a id="sym-1163633"></a>

## FAnalyticsProviderETEventCache::GetNumCachedEvents

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 456 · function

```
int FAnalyticsProviderETEventCache::GetNumCachedEvents() const
```

AST · строки 456–460

```
458 Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
459 Возвращает CachedEventEntries.Num()
```

<a id="sym-1163634"></a>

## FAnalyticsProviderETEventCache::SetPreallocatedPayloadSize

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 462 · function

```
void FAnalyticsProviderETEventCache::SetPreallocatedPayloadSize(int32 InPreallocatedPayloadSize)
```

AST · строки 462–478

```
464 Записывает в PreallocatedPayloadSize значение InPreallocatedPayloadSize
465 Если (PreallocatedPayloadSize < 0)
467   Записывает в PreallocatedPayloadSize значение MaximumPayloadSize
470 Если (PreallocatedPayloadSize < (int32)CachedEventUTF8Stream.GetAllocatedSize())
472   Объявляет — UE::TScopeLock ScopedLock(CachedEventsCS);
473   Объявляет — TArray<uint8> NewPayload;
474   Вызывает NewPayload.Reserve(PreallocatedPayloadSize)
475   Записывает в NewPayload значение CachedEventUTF8Stream
476   Записывает в CachedEventUTF8Stream значение NewPayload
```

<a id="sym-1163635"></a>

## FAnalyticsProviderETEventCache::GetSetPreallocatedPayloadSize

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 480 · function

```
int32 FAnalyticsProviderETEventCache::GetSetPreallocatedPayloadSize() const
```

AST · строки 480–483

```
482 Возвращает PreallocatedPayloadSize
```

<a id="sym-1163636"></a>

## FAnalyticsProviderETEventCacheTest::RunTest

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsProviderETEventCache.cpp, строка 491 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnalyticsProviderETEventCacheTest,"System.Analytics.AnalyticsETEventCache",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FAnalyticsProviderETEventCacheTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 491–559

```
494 Объявляет — TGuardValue<bool> GuardTestSetting(EventCacheStatic::bUseZeroDateOffset, true);
496 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS { FString TheTestName = "BasicStrings"
499 Объявляет — FAnalyticsProviderETEventCache cache;
500 Вызывает cache.AddToCache(TheTestName, MakeAnalyticsEventAttributeArray( TEXT("ConstantStringAttribute"), TEXT("ConstantStringValue"), TEXT("FStringStringAttribute"), FString("FStringValue") ))
505 Объявляет — FString ExpectedResult = "{\"Events\":[{\"EventName\":\"BasicStrings\",\"DateOffset\":\"+00:00:00.000\",\"ConstantStringAttribute\":\"ConstantStringValue\",\"FStringStringAttribute\":\"FStringValue\"}]}";
506 Вызывает TestEqual(TheTestName, cache.FlushCache(), ExpectedResult)
```

<a id="sym-1163637"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnalyticsSessionSummary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1163638"></a>

## AnalyticsManagerProperties::IsReserved

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 43 · function

```
bool AnalyticsManagerProperties::IsReserved(const FString & Key)
```

Возвращает результат ReservedKeys.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ReservedKeys.Contains(Key)
```

<a id="sym-1163639"></a>

## AnalyticsSessionUtils::GetDefaultSavedDir

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 58 · function

```
FString AnalyticsSessionUtils::GetDefaultSavedDir()
```

AST · строки 58–64

```
63 Возвращает FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("Common"), TEXT("Analytics"))
```

<a id="sym-1163640"></a>

## AnalyticsSessionUtils::GetAnalyticsPropertyFilenamePattern

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 66 · function

```
FRegexPattern AnalyticsSessionUtils::GetAnalyticsPropertyFilenamePattern()
```

AST · строки 66–70

```
69 Возвращает FRegexPattern(TEXT(R"((^[0-9A-Za-z]+)_([0-9]+)_([0-9]+)(_[0-9]+)?_(.*))"))
```

<a id="sym-1163641"></a>

## AnalyticsSessionUtils::TryAcquiringOrphanGroupsOwnership

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 73 · function

```
bool AnalyticsSessionUtils::TryAcquiringOrphanGroupsOwnership(const FString & SessionRootPath,const FString & PrincipalProcessName,uint32 CurrentProcessId)
```

AST · строки 73–112

```
77 Объявляет — FAnalyticsPropertyStore OwnerStore;
78 Объявляет — FString OrphanOwnerFilePathname = SessionRootPath / AnalyticsSessionUtils::OrphanSessionsOwnerFilename;
80 Объявляет — bool bAcquiredOwnership = false;
83 Объявляет — FSystemWideCriticalSection SysWideLock(AnalyticsSessionUtils::OrphanSessionsOwnerCriticalSectionName, FTimespan::Zero());
84 Если (SysWideLock.IsValid())
86   Если (IFileManager::Get().FileExists(*OrphanOwnerFilePathname))
88     Если (OwnerStore.Load(OrphanOwnerFilePathname))
90       Объявляет — IAnalyticsPropertyStore::EStatusCode Status = OwnerStore.Set(PrincipalProcessName, CurrentProcessId, [](const uint32* Actual, const int32& ProposedValue) { return Actual == nullptr || *Actual == 0 || !FPlatformProcess::IsApplicationRunning(*Actual); });
93       Записывает в bAcquiredOwnership значение (Status == IAnalyticsPropertyStore::EStatusCode::Success)
95     Иначе
97       Вызывает IFileManager::Get().Delete(*OrphanOwnerFilePathname)
100   Иначе
100     Если (OwnerStore.Create(OrphanOwnerFilePathname, /*Capacity*/1 * 1024))
102       Записывает в bAcquiredOwnership значение OwnerStore.Set(PrincipalProcessName, CurrentProcessId) == IAnalyticsPropertyStore::EStatusCode::Success
105   Если (bAcquiredOwnership)
107     Вызывает OwnerStore.Flush()
111 Возвращает bAcquiredOwnership
```

<a id="sym-1163642"></a>

## AnalyticsSessionUtils::TryAcquiringOrphanGroupsOwnership::__anonac85570f0102

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 91 · function

```
AnalyticsSessionUtils::TryAcquiringOrphanGroupsOwnership::__anonac85570f0102(const uint32* Actual, const int32& ProposedValue)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает Actual == nullptr || *Actual == 0 || !FPlatformProcess::IsApplicationRunning(*Actual)
```

<a id="sym-1163643"></a>

## AnalyticsSessionUtils::ReleaseOrphanGroupsOwnership

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 115 · function

```
void AnalyticsSessionUtils::ReleaseOrphanGroupsOwnership(const FString & SessionRootPath,const FString & PrincipalProcessName,uint32 CurrentProcessId)
```

AST · строки 115–139

```
117 Объявляет — FString OrphanOwnerFilePathname = SessionRootPath / AnalyticsSessionUtils::OrphanSessionsOwnerFilename;
118 Если (IFileManager::Get().FileExists(*OrphanOwnerFilePathname))
121   Объявляет — FSystemWideCriticalSection SysWideLock(AnalyticsSessionUtils::OrphanSessionsOwnerCriticalSectionName, FTimespan::Zero());
122   Если (SysWideLock.IsValid())
125     Объявляет — FAnalyticsPropertyStore OwnerStore;
126     Если (OwnerStore.Load(OrphanOwnerFilePathname))
129       Объявляет — IAnalyticsPropertyStore::EStatusCode Status = OwnerStore.Set(PrincipalProcessName, static_cast<uint32>(0), [CurrentProcessId](const uint32* Actual, const uint32& Proposed) { return Actual == nullptr || *Actual == CurrentProcessId; });
132       Если (Status == IAnalyticsPropertyStore::EStatusCode::Success)
134         Вызывает OwnerStore.Flush()
```

<a id="sym-1163644"></a>

## AnalyticsSessionUtils::ReleaseOrphanGroupsOwnership::__anonac85570f0202

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 130 · function

```
AnalyticsSessionUtils::ReleaseOrphanGroupsOwnership::__anonac85570f0202(const uint32* Actual, const uint32& Proposed)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [CurrentProcessId]
130 Возвращает Actual == nullptr || *Actual == CurrentProcessId
```

<a id="sym-1163645"></a>

## LexToString

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 144 · function

```
const TCHAR * LexToString(EAnalyticsSessionShutdownType ShutdownTypeCode)
```

AST · строки 144–170

```
146 Выбор ветви — switch (ShutdownTypeCode)
148   Ветка EAnalyticsSessionShutdownType::Shutdown
149     Возвращает TEXT("Shutdown")
151   Ветка EAnalyticsSessionShutdownType::Terminated
152     Возвращает TEXT("Terminated")
154   Ветка EAnalyticsSessionShutdownType::Debugged
155     Возвращает TEXT("Debugger")
157   Ветка EAnalyticsSessionShutdownType::Crashed
158     Возвращает TEXT("Crashed")
160   Ветка EAnalyticsSessionShutdownType::Abnormal
161     Возвращает TEXT("AbnormalShutdown")
163   Ветка EAnalyticsSessionShutdownType::Hang
164     Возвращает TEXT("Hang")
166   Ветка EAnalyticsSessionShutdownType::Unknown
167   Ветка default
168     Возвращает TEXT("Unknown")
```

<a id="sym-1163646"></a>

## FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 176 · function

```
FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager(const FString & InProcessName,const FString & InProcessGroupId,const FString & InUserId,const FString & InAppId,const FString & InAppVersion,const FString & InSessionId,const FString & InSavedDir)
```

AST · строки 176–179

```
177 Инициализирует — : FAnalyticsSessionSummaryManager(InProcessName, InProcessGroupId, FPlatformProcess::GetCurrentProcessId(), FPlatformProcess::GetCurrentProcessId(), InUserId, InAppId, InAppVersion, InSessionId, InSavedDir)
178 Пустое тело функции.
```

<a id="sym-1163647"></a>

## FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 181 · function

```
FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager(const FString & InProcessName,const FString & InProcessGroupId,uint32 InPrincipalProcessId,const FString & InSavedDir)
```

AST · строки 181–184

```
182 Инициализирует — : FAnalyticsSessionSummaryManager(InProcessName, InProcessGroupId, FPlatformProcess::GetCurrentProcessId(), InPrincipalProcessId, FString(), FString(), FString(), FString(), InSavedDir)
183 Пустое тело функции.
```

<a id="sym-1163648"></a>

## FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 186 · function

```
FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager(const FString & InProcessName,const FString & InProcessGroupId,uint32 InCurrentProcessId,uint32 InPrincipalProcessId,const FString & InUserId,const FString & InAppId,const FString & InAppVersion,const FString & InSessionId,const FString & InSavedDir)
```

AST · строки 186–214

```
187 Инициализирует — : ProcessName(InProcessName) , ProcessGroupId(InProcessGroupId) , UserId(InUserId) , AppId(InAppId) , AppVersion(InAppVersion) , SessionId(InSessionId) , SessionRootPath(InSavedDir) , CurrentProcessId(InCurrentProcessId) , PrincipalProcessId(InPrincipalProcessId) , StoreCounter(0) , NextOrphanSessionCheckTimeSecs(FPlatformTime::Seconds()) , bOrphanGroupOwner(false) , bIsPrincipal(InCurrentProcessId == InPrincipalProcessId)
201 Если (SessionRootPath.IsEmpty() || !IFileManager::Get().DirectoryExists(*SessionRootPath))
203   Записывает в SessionRootPath значение AnalyticsSessionUtils::GetDefaultSavedDir()
207 Вызывает IFileManager::Get().MakeDirectory(*SessionRootPath, /*Tree*/true)
210 Если (IsPrincipalProcess())
212   Записывает в bOrphanGroupOwner значение AnalyticsSessionUtils::TryAcquiringOrphanGroupsOwnership(SessionRootPath, ProcessName, CurrentProcessId)
```

<a id="sym-1163649"></a>

## FAnalyticsSessionSummaryManager::~FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 216 · function

```
FAnalyticsSessionSummaryManager::~FAnalyticsSessionSummaryManager()
```

AST · строки 216–222

```
218 Если (bOrphanGroupOwner)
220   Вызывает AnalyticsSessionUtils::ReleaseOrphanGroupsOwnership(SessionRootPath, ProcessName, CurrentProcessId)
```

<a id="sym-1163650"></a>

## FAnalyticsSessionSummaryManager::MakeStore

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 224 · function

```
TSharedPtr<IAnalyticsPropertyStore> FAnalyticsSessionSummaryManager::MakeStore(uint32 InitialCapacity)
```

AST · строки 224–253

```
227 Объявляет — FString PropertyStorePathname = SessionRootPath / FString::Printf(TEXT("%s_%d_%d_%d_%s"), *ProcessGroupId, PrincipalProcessId, CurrentProcessId, StoreCounter, *ProcessName);
229 Объявляет — TSharedPtr<FAnalyticsPropertyStore> PropertyStore = MakeShared<FAnalyticsPropertyStore>();
230 Если (PropertyStore && PropertyStore->Create(PropertyStorePathname, InitialCapacity))
233   Если (IsPrincipalProcess() && StoreCounter == 0)
236     Вызывает AnalyticsManagerProperties::InternalSessionUserId.Set(PropertyStore.Get(), UserId)
237     Вызывает AnalyticsManagerProperties::InternalSessionAppId.Set(PropertyStore.Get(), AppId)
238     Вызывает AnalyticsManagerProperties::InternalSessionAppVersion.Set(PropertyStore.Get(), AppVersion)
239     Вызывает AnalyticsManagerProperties::InternalSessionId.Set(PropertyStore.Get(), SessionId)
242   Операция — ++StoreCounter
244 Иначе
246   Вызывает PropertyStore.Reset()
249 Вызывает WeakPropertyStores.Add(PropertyStore)
250 Вызывает PruneTrackedPropertyStores()
252 Возвращает StaticCastSharedPtr<IAnalyticsPropertyStore>(PropertyStore)
```

<a id="sym-1163651"></a>

## FAnalyticsSessionSummaryManager::SetSender

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 255 · function

```
void FAnalyticsSessionSummaryManager::SetSender(TSharedPtr<IAnalyticsSessionSummarySender> Sender)
```

Выполняет присваивание SummarySender из Sender. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в SummarySender значение Sender
```

<a id="sym-1163652"></a>

## FAnalyticsSessionSummaryManager::SetUserId

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 260 · function

```
void FAnalyticsSessionSummaryManager::SetUserId(const FString & InUserId)
```

AST · строки 260–274

```
262 Записывает в UserId значение InUserId
264 Вызывает PruneTrackedPropertyStores()
266 Перебор — for (TWeakPtr<IAnalyticsPropertyStore>& WeakPropertyStore : WeakPropertyStores)
268   Если (TSharedPtr<IAnalyticsPropertyStore> PropertyStore = WeakPropertyStore.Pin())
270     Вызывает AnalyticsManagerProperties::InternalSessionUserId.Set(PropertyStore.Get(), UserId)
271     Вызывает PropertyStore->Flush()
```

<a id="sym-1163653"></a>

## FAnalyticsSessionSummaryManager::Shutdown

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 276 · function

```
void FAnalyticsSessionSummaryManager::Shutdown(bool bDiscard)
```

AST · строки 276–304

```
278 Если (SummarySender)
281   Объявляет — TMap<FString, FProcessGroup> PropertyFiles = GetSessionFiles();
282   Если (const FProcessGroup* ProcessGroup = PropertyFiles.Find(ProcessGroupId))
284     Если (bDiscard)
286       Вызывает CleanupFiles(ProcessGroup->PropertyFiles, /*bOnSuccess*/false)
288     Иначе
290       Вызывает ProcessSummary(ProcessGroupId, *ProcessGroup)
294 Иначе
294   Если (bDiscard)
296     Объявляет — TMap<FString, FProcessGroup> PropertyFiles = GetSessionFiles();
297     Если (const FProcessGroup* ProcessGroup = PropertyFiles.Find(ProcessGroupId))
299       Вызывает CleanupFiles(ProcessGroup->PropertyFiles, /*bOnSuccess*/false)
303 Записывает в StoreCounter значение 0
```

<a id="sym-1163654"></a>

## FAnalyticsSessionSummaryManager::Tick

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 306 · function

```
void FAnalyticsSessionSummaryManager::Tick()
```

AST · строки 306–330

```
308 Если (!SummarySender || !IsOrphanGroupsOwner())
310   Завершает вызов без значения
313 Если (FPlatformTime::Seconds() > NextOrphanSessionCheckTimeSecs)
315   Записывает в NextOrphanSessionCheckTimeSecs значение FPlatformTime::Seconds() + AnalyticsSessionUtils::OrphanSessionCheckPeriod.GetTotalSeconds()
318   Объявляет — TMap<FString, FProcessGroup> PropertyFiles = GetSessionFiles();
319   Перебор — for (const TPair<FString, FProcessGroup>& Pair : PropertyFiles)
321     Если (Pair.Value.PrincipalProcessId == PrincipalProcessId)
323       Переходит к следующей итерации — continue;
327     Вызывает ProcessSummary(/*ProcessGroupId*/Pair.Key, /*ProcessGroup*/Pair.Value)
```

<a id="sym-1163655"></a>

## FAnalyticsSessionSummaryManager::IsPrincipalProcess

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 332 · function

```
bool FAnalyticsSessionSummaryManager::IsPrincipalProcess() const
```

AST · строки 332–335

```
334 Возвращает bIsPrincipal
```

<a id="sym-1163656"></a>

## FAnalyticsSessionSummaryManager::PruneTrackedPropertyStores

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 337 · function

```
void FAnalyticsSessionSummaryManager::PruneTrackedPropertyStores()
```

AST · строки 337–346

```
339 Цикл — for (int32 index = WeakPropertyStores.Num() - 1; index >= 0; --index)
341   Если (!WeakPropertyStores[index].IsValid())
343     Вызывает WeakPropertyStores.RemoveAtSwap(index)
```

<a id="sym-1163657"></a>

## FAnalyticsSessionSummaryManager::GetSessionFiles

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 348 · function

```
TMap<FString,FAnalyticsSessionSummaryManager::FProcessGroup> FAnalyticsSessionSummaryManager::GetSessionFiles() const
```

AST · строки 348–416

```
350 Объявляет — TMap<FString, FProcessGroup> ProcessFiles;
353 Объявляет — FRegexPattern FilenamePattern = AnalyticsSessionUtils::GetAnalyticsPropertyFilenamePattern();
354 Вызывает IFileManager::Get().IterateDirectory(*SessionRootPath, [this, &ProcessFiles, &FilenamePattern](const TCHAR* Pathname, bool bIsDirectory) -> bool { if (!bIsDirectory) { // The property filename is "ProcessGroupGUID_PrincipalProcessId_WriterProcessId_StoreCount_WriterProcessName". The ProcessGroupGUID is expected to have EGuidFormats::Digits -> "00000A00C0000F000000000000000000" FRegexMatcher Matcher(FilenamePattern, FPaths::GetCleanFilename(Pathname)); if (Matcher.FindNext()) { FString FileProcessGroupId = Matcher.GetCaptureGroup(1); if (FileProcessGroupId != ProcessGroupId && !IsOrphanGroupsOwner()) { return true; // This file is from another process group and this manager is not allowed to process it, skip to the next file. } FPropertyFileInfo PropertyFileInfo; PropertyFileInfo.ProcessId = static_cast<uint32>(FCString::Atoi64(*Matcher.GetCaptureGroup(3))); PropertyFileInfo.ProcessName = Matcher.GetCaptureGroup(5); PropertyFileInfo.Pathname = Pathname; uint32 FilePrincipalProcessId = static_cast<uint32>(FCString::Atoi64(*Matcher.GetCaptureGroup(2))); FProcessGroup& ProcessGroup = ProcessFiles.FindOrAdd(FileProcessGroupId); ProcessGroup.PrincipalProcessId = FilePrincipalProcessId; if (FilePrincipalProcessId == PropertyFileInfo.ProcessId) // That file was produced by a principal process. { ProcessGroup.PrincipalProcessName = PropertyFileInfo.ProcessName; } ProcessGroup.PropertyFiles.Add(MoveTemp(PropertyFileInfo)); } } return true; // Continue to the next file. })
389 Если (IsOrphanGroupsOwner())
391   Вызывает check(IsPrincipalProcess())
393   Цикл — for (TMap<FString, FProcessGroup>::TIterator It = ProcessFiles.CreateIterator(); It; ++It)
396     Если (!It.Value().PrincipalProcessName.IsEmpty() && It.Value().PrincipalProcessName != ProcessName)
398       Вызывает It.RemoveCurrent()
401     Иначе
401       Если (It.Value().PrincipalProcessId != PrincipalProcessId)
403         Перебор — for (const FPropertyFileInfo& PropertyFileInfo : It.Value().PropertyFiles)
405           Если (FPlatformProcess::IsApplicationRunning(PropertyFileInfo.ProcessId))
407             Вызывает It.RemoveCurrent()
408             Выходит из ближайшего цикла или switch — break;
415 Возвращает ProcessFiles
```

<a id="sym-1163658"></a>

## FAnalyticsSessionSummaryManager::GetSessionFiles::__anonac85570f0302

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 355 · function

```
bool FAnalyticsSessionSummaryManager::GetSessionFiles::__anonac85570f0302(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 355–386

```
354 Захват лямбды — [this, &ProcessFiles, &FilenamePattern]
356 Если (!bIsDirectory)
359   Объявляет — FRegexMatcher Matcher(FilenamePattern, FPaths::GetCleanFilename(Pathname));
360   Если (Matcher.FindNext())
362     Объявляет — FString FileProcessGroupId = Matcher.GetCaptureGroup(1);
363     Если (FileProcessGroupId != ProcessGroupId && !IsOrphanGroupsOwner())
365       Возвращает true
368     Объявляет — FPropertyFileInfo PropertyFileInfo;
369     Записывает в PropertyFileInfo.ProcessId значение static_cast<uint32>(FCString::Atoi64(*Matcher.GetCaptureGroup(3)))
370     Записывает в PropertyFileInfo.ProcessName значение Matcher.GetCaptureGroup(5)
371     Записывает в PropertyFileInfo.Pathname значение Pathname
373     Объявляет — uint32 FilePrincipalProcessId = static_cast<uint32>(FCString::Atoi64(*Matcher.GetCaptureGroup(2)));
374     Объявляет — FProcessGroup& ProcessGroup = ProcessFiles.FindOrAdd(FileProcessGroupId);
375     Записывает в ProcessGroup.PrincipalProcessId значение FilePrincipalProcessId
377     Если (FilePrincipalProcessId == PropertyFileInfo.ProcessId)
379       Записывает в ProcessGroup.PrincipalProcessName значение PropertyFileInfo.ProcessName
382     Вызывает ProcessGroup.PropertyFiles.Add(MoveTemp(PropertyFileInfo))
385 Возвращает true
```

<a id="sym-1163659"></a>

## FAnalyticsSessionSummaryManager::ProcessSummary

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 418 · function

```
void FAnalyticsSessionSummaryManager::ProcessSummary(const FString & InProcessGroupId,const FProcessGroup & InProcessGroup)
```

AST · строки 418–504

```
421 Перебор — for (const FPropertyFileInfo& PropertyFileInfo : InProcessGroup.PropertyFiles)
423   Если (PropertyFileInfo.ProcessId != CurrentProcessId)
425     Если (FPlatformProcess::IsApplicationRunning(PropertyFileInfo.ProcessId))
427       Завершает вызов без значения
433 Если (InProcessGroupId != ProcessGroupId)
435   Вызывает checkf(IsOrphanGroupsOwner(), TEXT("Should not process summary of other process group if this wasn't allowed in first place."))
437   Объявляет — bool bExpired = false;
441   Перебор — for (const FPropertyFileInfo& PropertyFileInfo : InProcessGroup.PropertyFiles)
444     Объявляет — double FileAgeSecs = IFileManager::Get().GetFileAgeSeconds(*PropertyFileInfo.Pathname);
447     Если (FileAgeSecs > 0 && FileAgeSecs <= AnalyticsSessionUtils::ProcessGroupDeathGracePeriod.GetTotalSeconds())
449       Завершает вызов без значения
453     Если (InProcessGroup.PrincipalProcessId == PropertyFileInfo.ProcessId && FileAgeSecs > GetSessionExpirationAge().GetTotalSeconds())
455       Записывает в bExpired значение true
456       Выходит из ближайшего цикла или switch — break;
461   Если (bExpired || InProcessGroup.PrincipalProcessName.IsEmpty())
464     Вызывает CleanupFiles(InProcessGroup.PropertyFiles, /*bOnSuccess*/false)
465     Завершает вызов без значения
470 Объявляет — TArray<FAnalyticsEventAttribute> InternalProperties;
471 Объявляет — TArray<FAnalyticsEventAttribute> SummaryProperties;
472 Если (!AggregateSummaries(InProcessGroupId, InProcessGroup, SummaryProperties, InternalProperties))
474   Вызывает CleanupFiles(InProcessGroup.PropertyFiles, /*bOnSuccess*/false)
475   Завершает вызов без значения
479 Если (IsPrincipalProcess() && InProcessGroupId == ProcessGroupId)
482   Вызывает CleanupFiles(InProcessGroup.PropertyFiles, /*bOnSuccess*/true)
483   Вызывает SummarySender->SendSessionSummary(UserId, AppId, AppVersion, SessionId, SummaryProperties)
486 Иначе
489   Объявляет — const FAnalyticsEventAttribute* UserIdProp = InternalProperties.FindByPredicate([](const FAnalyticsEventAttribute& Candidate) { return Candidate.GetName() == AnalyticsManagerProperties::InternalSessionUserId.Key; });
490   Объявляет — const FAnalyticsEventAttribute* AppIdProp = InternalProperties.FindByPredicate([](const FAnalyticsEventAttribute& Candidate) { return Candidate.GetName() == AnalyticsManagerProperties::InternalSessionAppId.Key; });
491   Объявляет — const FAnalyticsEventAttribute* AppVersionProp = InternalProperties.FindByPredicate([](const FAnalyticsEventAttribute& Candidate) { return Candidate.GetName() == AnalyticsManagerProperties::InternalSessionAppVersion.Key; });
492   Объявляет — const FAnalyticsEventAttribute* SessionIdProp = InternalProperties.FindByPredicate([](const FAnalyticsEventAttribute& Candidate) { return Candidate.GetName() == AnalyticsManagerProperties::InternalSessionId.Key; });
494   Если (UserIdProp && AppIdProp && AppVersionProp && SessionIdProp)
496     Вызывает CleanupFiles(InProcessGroup.PropertyFiles, /*bOnSuccess*/true)
497     Вызывает SummarySender->SendSessionSummary(UserIdProp->GetValue(), AppIdProp->GetValue(), AppVersionProp->GetValue(), SessionIdProp->GetValue(), SummaryProperties)
499   Иначе
501     Вызывает CleanupFiles(InProcessGroup.PropertyFiles, /*bOnSuccess*/false)
```

<a id="sym-1163660"></a>

## FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0402

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 489 · function

```
FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0402(const FAnalyticsEventAttribute& Candidate)
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — []
489 Возвращает Candidate.GetName() == AnalyticsManagerProperties::InternalSessionUserId.Key
```

<a id="sym-1163661"></a>

## FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0502

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 490 · function

```
FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0502(const FAnalyticsEventAttribute& Candidate)
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — []
490 Возвращает Candidate.GetName() == AnalyticsManagerProperties::InternalSessionAppId.Key
```

<a id="sym-1163662"></a>

## FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0602

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 491 · function

```
FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0602(const FAnalyticsEventAttribute& Candidate)
```

Лямбда AST · строки 491–491

```
491 Захват лямбды — []
491 Возвращает Candidate.GetName() == AnalyticsManagerProperties::InternalSessionAppVersion.Key
```

<a id="sym-1163663"></a>

## FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0702

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 492 · function

```
FAnalyticsSessionSummaryManager::ProcessSummary::__anonac85570f0702(const FAnalyticsEventAttribute& Candidate)
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — []
492 Возвращает Candidate.GetName() == AnalyticsManagerProperties::InternalSessionId.Key
```

<a id="sym-1163664"></a>

## FAnalyticsSessionSummaryManager::AggregateSummaries

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 506 · function

```
bool FAnalyticsSessionSummaryManager::AggregateSummaries(const FString & InProcessGroupId,const FProcessGroup & ProcessGroup,TArray<FAnalyticsEventAttribute> & OutSummaryProperties,TArray<FAnalyticsEventAttribute> & OutInternalProperties)
```

AST · строки 506–610

```
508 Объявляет — FAnalyticsPropertyStore PropertyStore;
510 Объявляет — TSet<FString> SummaryKeys;
512 Объявляет — auto RenameKey = [](const FString& KeyToRename, const FString& FromProcess, const TSet<FString>& ExistingKeys, const TCHAR* Reason) { FString RenamedKey; int32 Index = 1; do { RenamedKey = FString::Printf(TEXT("%s_%d"), *KeyToRename, Index++); } while (ExistingKeys.Contains(RenamedKey)); UE_LOGF(LogAnalyticsSessionSummary, Warning, "Renamed key '%ls' from process '%ls' as '%ls'. Reason: %ls", *KeyToRename, *FromProcess, *RenamedKey, Reason); return RenamedKey; };
525 Объявляет — TArray<FString> MissingDataFromProcesses;
528 Перебор — for (const FPropertyFileInfo& PropertyFileInfo : ProcessGroup.PropertyFiles)
530   Если (PropertyStore.Load(PropertyFileInfo.Pathname))
532     Если (PropertyStore.Contains(AnalyticsManagerProperties::InternalWasProcessed.Key))
534       Возвращает false
537     Объявляет — int32 ShutdownTypeCode;
538     Если (PropertyStore.Get(ShutdownTypeCodeProperty.Key, ShutdownTypeCode) == IAnalyticsPropertyStore::EStatusCode::Success)
541       Если (!SummaryKeys.Contains(AnalyticsManagerProperties::ShutdownType.Key))
544         Вызывает OutSummaryProperties.Emplace(AnalyticsManagerProperties::ShutdownType.Key, LexToString(static_cast<EAnalyticsSessionShutdownType>(ShutdownTypeCode)))
545         Вызывает SummaryKeys.Add(AnalyticsManagerProperties::ShutdownType.Key)
549     Вызывает PropertyStore.VisitAll([&PropertyFileInfo, &OutSummaryProperties, &OutInternalProperties, &RenameKey, &SummaryKeys](FAnalyticsEventAttribute&& Attr) { if (Attr.GetName().StartsWith(AnalyticsManagerProperties::InternalPropertyPrefix)) { SummaryKeys.Add(Attr.GetName()); OutInternalProperties.Emplace(Attr); } else if (AnalyticsManagerProperties::IsReserved(Attr.GetName())) { FString RenamedKey = RenameKey(Attr.GetName(), PropertyFileInfo.ProcessName, SummaryKeys, TEXT("Key name is reserved.")); SummaryKeys.Add(RenamedKey); OutSummaryProperties.Emplace(RenamedKey, Attr.GetValue()); } else if (!SummaryKeys.Contains(Attr.GetName())) { SummaryKeys.Add(Attr.GetName()); OutSummaryProperties.Emplace(Attr); } else // Deal with key collisions. Keys are supposed to be unique. Duplication should be easy to spot during developement. { FString RenamedKey = RenameKey(Attr.GetName(), PropertyFileInfo.ProcessName, SummaryKeys, TEXT("Key collision between processes of a group.")); SummaryKeys.Add(Attr.GetName()); OutSummaryProperties.Emplace(RenamedKey, Attr.GetValue()); } })
576     Вызывает AnalyticsManagerProperties::InternalWasProcessed.Set(&PropertyStore, true)
577     Вызывает PropertyStore.Flush()
579   Иначе
579     Если (PropertyFileInfo.ProcessId == ProcessGroup.PrincipalProcessId)
582       Возвращает false
584     Иначе
587       Вызывает MissingDataFromProcesses.Add(PropertyFileInfo.ProcessName)
592 Если (const FAnalyticsEventAttribute* InternalSessionId = OutInternalProperties.FindByPredicate([](const FAnalyticsEventAttribute& Candidate) { return Candidate.GetName() == AnalyticsManagerProperties::InternalSessionId.Key; }))
594   Вызывает OutSummaryProperties.Emplace(AnalyticsManagerProperties::SessionId.Key, InternalSessionId->GetValue())
597 Если (MissingDataFromProcesses.Num())
600   Вызывает OutSummaryProperties.Emplace(AnalyticsManagerProperties::MissingDataFrom.Key, FString::Join(MissingDataFromProcesses, TEXT(",")))
604 Вызывает OutSummaryProperties.Emplace(AnalyticsManagerProperties::DelayedSend.Key, InProcessGroupId != ProcessGroupId)
607 Вызывает OutSummaryProperties.Emplace(AnalyticsManagerProperties::SentFrom.Key, ProcessName)
609 Возвращает true
```

<a id="sym-1163665"></a>

## FAnalyticsSessionSummaryManager::AggregateSummaries::__anonac85570f0802

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 513 · function

```
FAnalyticsSessionSummaryManager::AggregateSummaries::__anonac85570f0802(const FString& KeyToRename, const FString& FromProcess, const TSet<FString>& ExistingKeys, const TCHAR* Reason)
```

Лямбда AST · строки 513–523

```
512 Захват лямбды — []
514 Объявляет — FString RenamedKey;
515 Объявляет — int32 Index = 1;
516 Тело цикла — do
518   Записывает в RenamedKey значение FString::Printf(TEXT("%s_%d"), *KeyToRename, Index++)
516 Условие продолжения — (ExistingKeys.Contains(RenamedKey))
521 Вызывает UE_LOGF(LogAnalyticsSessionSummary, Warning, "Renamed key '%ls' from process '%ls' as '%ls'. Reason: %ls", *KeyToRename, *FromProcess, *RenamedKey, Reason)
522 Возвращает RenamedKey
```

<a id="sym-1163666"></a>

## FAnalyticsSessionSummaryManager::AggregateSummaries::__anonac85570f0902

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 550 · function

```
FAnalyticsSessionSummaryManager::AggregateSummaries::__anonac85570f0902(FAnalyticsEventAttribute&& Attr)
```

Лямбда AST · строки 550–573

```
549 Захват лямбды — [&PropertyFileInfo, &OutSummaryProperties, &OutInternalProperties, &RenameKey, &SummaryKeys]
551 Если (Attr.GetName().StartsWith(AnalyticsManagerProperties::InternalPropertyPrefix))
553   Вызывает SummaryKeys.Add(Attr.GetName())
554   Вызывает OutInternalProperties.Emplace(Attr)
556 Иначе
556   Если (AnalyticsManagerProperties::IsReserved(Attr.GetName()))
558     Объявляет — FString RenamedKey = RenameKey(Attr.GetName(), PropertyFileInfo.ProcessName, SummaryKeys, TEXT("Key name is reserved."));
559     Вызывает SummaryKeys.Add(RenamedKey)
560     Вызывает OutSummaryProperties.Emplace(RenamedKey, Attr.GetValue())
562   Иначе
562     Если (!SummaryKeys.Contains(Attr.GetName()))
564       Вызывает SummaryKeys.Add(Attr.GetName())
565       Вызывает OutSummaryProperties.Emplace(Attr)
567     Иначе
569       Объявляет — FString RenamedKey = RenameKey(Attr.GetName(), PropertyFileInfo.ProcessName, SummaryKeys, TEXT("Key collision between processes of a group."));
570       Вызывает SummaryKeys.Add(Attr.GetName())
571       Вызывает OutSummaryProperties.Emplace(RenamedKey, Attr.GetValue())
```

<a id="sym-1163667"></a>

## FAnalyticsSessionSummaryManager::AggregateSummaries::__anonac85570f0a02

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 592 · function

```
FAnalyticsSessionSummaryManager::AggregateSummaries::__anonac85570f0a02(const FAnalyticsEventAttribute& Candidate)
```

Лямбда AST · строки 592–592

```
592 Захват лямбды — []
592 Возвращает Candidate.GetName() == AnalyticsManagerProperties::InternalSessionId.Key
```

<a id="sym-1163668"></a>

## FAnalyticsSessionSummaryManager::CleanupFiles

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 612 · function

```
bool FAnalyticsSessionSummaryManager::CleanupFiles(const TArray<FPropertyFileInfo> & PropertyFiles,bool bOnSuccess)
```

AST · строки 612–622

```
616 Объявляет — bool bAllDeleted = true;
617 Перебор — for (const FPropertyFileInfo& PropertyFileInfo : PropertyFiles)
619   Обновляет bAllDeleted операцией &= с IFileManager::Get().Delete(*PropertyFileInfo.Pathname, /*MustExist*/false, /*EvenReadOnly*/true, /*Quiet*/true)
621 Возвращает bAllDeleted
```

<a id="sym-1163669"></a>

## FAnalyticsSessionSummaryManager::CleanupExpiredFiles

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 624 · function

```
void FAnalyticsSessionSummaryManager::CleanupExpiredFiles(const FString & SavedDir)
```

AST · строки 624–658

```
626 Объявляет — FString SessionRootPath = SavedDir.IsEmpty() ? AnalyticsSessionUtils::GetDefaultSavedDir() : SavedDir;
629 Если (!IFileManager::Get().DirectoryExists(*SessionRootPath))
631   Завершает вызов без значения
635 Объявляет — FRegexPattern FilenamePattern = AnalyticsSessionUtils::GetAnalyticsPropertyFilenamePattern();
636 Вызывает IFileManager::Get().IterateDirectory(*SessionRootPath, [&FilenamePattern](const TCHAR* Pathname, bool bIsDirectory) -> bool { if (bIsDirectory) { return true; // Continue. } FRegexMatcher Matcher(FilenamePattern, FPaths::GetCleanFilename(Pathname)); if (Matcher.FindNext()) { // Time since the last file modification. double FileAgeSecs = IFileManager::Get().GetFileAgeSeconds(Pathname); // Add up an extra day to the normal expiration delay so that we never clean up files that are on the edge. if (FileAgeSecs > GetSessionExpirationAge().GetTotalSeconds() + FTimespan::FromDays(1.0).GetTotalSeconds()) { IFileManager::Get().Delete(Pathname); } } return true; })
```

<a id="sym-1163670"></a>

## FAnalyticsSessionSummaryManager::CleanupExpiredFiles::__anonac85570f0b02

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummaryManager.cpp, строка 637 · function

```
bool FAnalyticsSessionSummaryManager::CleanupExpiredFiles::__anonac85570f0b02(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 637–657

```
636 Захват лямбды — [&FilenamePattern]
638 Если (bIsDirectory)
640   Возвращает true
643 Объявляет — FRegexMatcher Matcher(FilenamePattern, FPaths::GetCleanFilename(Pathname));
644 Если (Matcher.FindNext())
647   Объявляет — double FileAgeSecs = IFileManager::Get().GetFileAgeSeconds(Pathname);
650   Если (FileAgeSecs > GetSessionExpirationAge().GetTotalSeconds() + FTimespan::FromDays(1.0).GetTotalSeconds())
652     Вызывает IFileManager::Get().Delete(Pathname)
656 Возвращает true
```

<a id="sym-1163671"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummarySender.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnalyticsSessionSummarySender,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1163672"></a>

## FAnalyticsSessionSummarySender::FAnalyticsSessionSummarySender

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummarySender.cpp, строка 12 · function

```
FAnalyticsSessionSummarySender::FAnalyticsSessionSummarySender(IAnalyticsProviderET & Provider,TFunction<bool (const FAnalyticsEventAttribute &)> ShouldEmitFilterFunc)
```

AST · строки 12–16

```
13 Инициализирует — : AnalyticsProvider(Provider) , ShouldEmitPropFunc(MoveTemp(ShouldEmitFilterFunc))
15 Пустое тело функции.
```

<a id="sym-1163673"></a>

## FAnalyticsSessionSummarySender::SendSessionSummary

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummarySender.cpp, строка 18 · function

```
bool FAnalyticsSessionSummarySender::SendSessionSummary(const FString & UserId,const FString & AppId,const FString & AppVersion,const FString & SessionId,const TArray<FAnalyticsEventAttribute> & Properties)
```

AST · строки 18–75

```
20 Объявляет — TArray<FAnalyticsEventAttribute> AnalyticsAttributes;
23 Вызывает AnalyticsAttributes.Emplace(TEXT("SummarySenderAppId"), AnalyticsProvider.GetAppID())
24 Вызывает AnalyticsAttributes.Emplace(TEXT("SummarySenderAppVersion"), AnalyticsProvider.GetAppVersion())
25 Вызывает AnalyticsAttributes.Emplace(TEXT("SummarySenderEngineVersion"), FEngineVersion::Current().ToString(EVersionComponent::Changelist))
26 Вызывает AnalyticsAttributes.Emplace(TEXT("SummarySenderUserId"), AnalyticsProvider.GetUserID())
27 Вызывает AnalyticsAttributes.Emplace(TEXT("SummarySenderSessionId"), AnalyticsProvider.GetSessionID())
29 Перебор — for (const FAnalyticsEventAttribute& Property : Properties)
32   Если (!ShouldEmitPropFunc || ShouldEmitPropFunc(Property))
34     Вызывает AnalyticsAttributes.Emplace(Property)
39 Вызывает AnalyticsAttributes.Sort([](const FAnalyticsEventAttribute& Lhs, const FAnalyticsEventAttribute& Rhs){ return Lhs.GetName() < Rhs.GetName(); })
42 Если (AnalyticsProvider.GetSessionID().Contains(SessionId))
44   Вызывает AnalyticsProvider.RecordEvent(TEXT("SessionSummary"), AnalyticsAttributes)
46 Иначе
50   Объявляет — TSharedPtr<IAnalyticsProviderET> TempSummaryProvider = FAnalyticsET::Get().CreateAnalyticsProvider(AnalyticsProvider.GetConfig());
53   Объявляет — FGuid SessionGuid;
54   Вызывает FGuid::Parse(*SessionId, SessionGuid)
55   Вызывает TempSummaryProvider->SetUserID(*UserId)
56   Вызывает TempSummaryProvider->SetAppID(*AppId)
57   Вызывает TempSummaryProvider->SetAppVersion(*AppVersion)
58   Вызывает TempSummaryProvider->SetSessionID(SessionGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces))
61   Вызывает TempSummaryProvider->RecordEvent(TEXT("SessionSummary"), AnalyticsAttributes)
64   Вызывает TempSummaryProvider->BlockUntilFlushed(2.0f)
73 Вызывает UE_LOGF(LogAnalyticsSessionSummarySender, Log, "Sent summary session report for: AppId=%ls SessionId=%ls", *AppId, *SessionId)
74 Возвращает true
```

<a id="sym-1163674"></a>

## FAnalyticsSessionSummarySender::SendSessionSummary::__anon3f11e6750102

Source/Runtime/Analytics/AnalyticsET/Private/AnalyticsSessionSummarySender.cpp, строка 39 · function

```
FAnalyticsSessionSummarySender::SendSessionSummary::__anon3f11e6750102(const FAnalyticsEventAttribute& Lhs, const FAnalyticsEventAttribute& Rhs)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает Lhs.GetName() < Rhs.GetName()
```

<a id="sym-1163675"></a>

## FAnalyticsUserAgentCache::FAnalyticsUserAgentCache

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 50 · function

```
FAnalyticsUserAgentCache::FAnalyticsUserAgentCache()
```

AST · строки 50–54

```
51 Инициализирует — : CachedUserAgent() , CachedAgentVersion(0)
53 Пустое тело функции.
```

<a id="sym-1163676"></a>

## FAnalyticsUserAgentCache::GetUserAgent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 56 · function

```
FString FAnalyticsUserAgentCache::GetUserAgent()
```

AST · строки 56–64

```
58 Если (CachedUserAgent.IsEmpty() || CachedAgentVersion != FPlatformHttp::GetDefaultUserAgentVersion())
60   Вызывает UpdateUserAgent()
63 Возвращает CachedUserAgent
```

<a id="sym-1163677"></a>

## FAnalyticsUserAgentCache::UpdateUserAgent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 67 · function

```
void FAnalyticsUserAgentCache::UpdateUserAgent()
```

AST · строки 67–76

```
69 Объявляет — static TSet<FString> AllowedProjectComments(GetAllowedProjectComments());
70 Объявляет — static TSet<FString> AllowedPlatformComments(GetAllowedPlatformComments());
72 Объявляет — FDefaultUserAgentBuilder Builder = FPlatformHttp::GetDefaultUserAgentBuilder();
73 Вызывает Builder.SetProjectName(TEXT("PROJECTNAME"))
74 Записывает в CachedUserAgent значение Builder.BuildUserAgentString(&AllowedProjectComments, &AllowedPlatformComments)
75 Записывает в CachedAgentVersion значение Builder.GetAgentVersion()
```

<a id="sym-1163678"></a>

## FAnalyticsUserAgentCache::GetAllowedProjectComments

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 78 · function

```
TSet<FString> FAnalyticsUserAgentCache::GetAllowedProjectComments()
```

AST · строки 78–86

```
80 Объявляет — TArray<FString> AllowedProjectComments;
81 Если (AnalyticsProviderETCvars::CVarDefaultUserAgentCommentsEnabled.GetValueOnAnyThread())
83   Вызывает GConfig->GetArray(TEXT("Analytics"), TEXT("AllowedUserAgentProjectComments"), AllowedProjectComments, GEngineIni)
85 Возвращает TSet<FString>(MoveTemp(AllowedProjectComments))
```

<a id="sym-1163679"></a>

## FAnalyticsUserAgentCache::GetAllowedPlatformComments

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 88 · function

```
TSet<FString> FAnalyticsUserAgentCache::GetAllowedPlatformComments()
```

AST · строки 88–96

```
90 Объявляет — TArray<FString> AllowedPlatformComments;
91 Если (AnalyticsProviderETCvars::CVarDefaultUserAgentCommentsEnabled.GetValueOnAnyThread())
93   Вызывает GConfig->GetArray(TEXT("Analytics"), TEXT("AllowedUserAgentPlatformComments"), AllowedPlatformComments, GEngineIni)
95 Возвращает TSet<FString>(MoveTemp(AllowedPlatformComments))
```

<a id="sym-1163680"></a>

## FAnalyticsUserAgentCache::ParseCommentSet

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 98 · function

```
TSet<FString> FAnalyticsUserAgentCache::ParseCommentSet(const FString & CommentBlob)
```

AST · строки 98–103

```
100 Объявляет — TArray<FString> Comments;
101 Вызывает CommentBlob.ParseIntoArray(Comments, TEXT(";"))
102 Возвращает TSet<FString>(MoveTemp(Comments))
```

<a id="sym-1163681"></a>

## FAnalyticsProviderET::FAnalyticsProviderET

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 125 · prototype

```
FAnalyticsProviderET::FAnalyticsProviderET(const FAnalyticsET::Config & ConfigValues)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163717)

<a id="sym-1163682"></a>

## FAnalyticsProviderET::Tick

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 129 · prototype

```
bool FAnalyticsProviderET::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163718)

<a id="sym-1163683"></a>

## FAnalyticsProviderET::StartSession

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 133 · prototype

```
bool FAnalyticsProviderET::StartSession(FString InSessionID,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163720)

<a id="sym-1163684"></a>

## FAnalyticsProviderET::EndSession

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 134 · prototype

```
void FAnalyticsProviderET::EndSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163721)

<a id="sym-1163685"></a>

## FAnalyticsProviderET::FlushEvents

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 135 · prototype

```
void FAnalyticsProviderET::FlushEvents()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163723)

<a id="sym-1163686"></a>

## FAnalyticsProviderET::SetAppID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 137 · prototype

```
void FAnalyticsProviderET::SetAppID(FString && AppID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163727)

<a id="sym-1163687"></a>

## FAnalyticsProviderET::SetAppVersion

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 138 · prototype

```
void FAnalyticsProviderET::SetAppVersion(FString && AppVersion)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163728)

<a id="sym-1163688"></a>

## FAnalyticsProviderET::SetUserID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 139 · prototype

```
void FAnalyticsProviderET::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163729)

<a id="sym-1163689"></a>

## FAnalyticsProviderET::GetUserID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 140 · prototype

```
FString FAnalyticsProviderET::GetUserID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163730)

<a id="sym-1163690"></a>

## FAnalyticsProviderET::GetSessionID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 142 · prototype

```
FString FAnalyticsProviderET::GetSessionID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163731)

<a id="sym-1163691"></a>

## FAnalyticsProviderET::SetSessionID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 143 · prototype

```
bool FAnalyticsProviderET::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163732)

<a id="sym-1163692"></a>

## FAnalyticsProviderET::ShouldRecordEvent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 145 · prototype

```
bool FAnalyticsProviderET::ShouldRecordEvent(const FString & EventName) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163733)

<a id="sym-1163693"></a>

## FAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 146 · prototype

```
void FAnalyticsProviderET::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163734)

<a id="sym-1163694"></a>

## FAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 147 · prototype

```
void FAnalyticsProviderET::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163735)

<a id="sym-1163695"></a>

## FAnalyticsProviderET::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 148 · prototype

```
void FAnalyticsProviderET::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163736)

<a id="sym-1163696"></a>

## FAnalyticsProviderET::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 149 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderET::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163737)

<a id="sym-1163697"></a>

## FAnalyticsProviderET::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 150 · prototype

```
int32 FAnalyticsProviderET::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163738)

<a id="sym-1163698"></a>

## FAnalyticsProviderET::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 151 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderET::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163739)

<a id="sym-1163699"></a>

## FAnalyticsProviderET::SetEventCallback

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 152 · prototype

```
void FAnalyticsProviderET::SetEventCallback(const OnEventRecorded & Callback)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163740)

<a id="sym-1163700"></a>

## FAnalyticsProviderET::SetUrlDomain

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 154 · prototype

```
void FAnalyticsProviderET::SetUrlDomain(const FString & Domain,const TArray<FString> & AltDomains)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163742)

<a id="sym-1163701"></a>

## FAnalyticsProviderET::SetUrlPath

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 155 · prototype

```
void FAnalyticsProviderET::SetUrlPath(const FString & Path)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163743)

<a id="sym-1163702"></a>

## FAnalyticsProviderET::SetHeader

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 156 · prototype

```
void FAnalyticsProviderET::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163744)

<a id="sym-1163703"></a>

## FAnalyticsProviderET::BlockUntilFlushed

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 157 · prototype

```
void FAnalyticsProviderET::BlockUntilFlushed(float InTimeoutSec)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163745)

<a id="sym-1163704"></a>

## FAnalyticsProviderET::SetShouldRecordEventFunc

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 158 · prototype

```
void FAnalyticsProviderET::SetShouldRecordEventFunc(const ShouldRecordEventFunction & InShouldRecordEventFunc)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163746)

<a id="sym-1163705"></a>

## FAnalyticsProviderET::OnPreAnalyticsEventProcessed

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 159 · function

```
FOnPreAnalyticsEventProcessed & FAnalyticsProviderET::OnPreAnalyticsEventProcessed()
```

Границы Ctags · строки 159–159

```
159 Возвращает OnPreAnalyticsEventProcessedDelegate
```

<a id="sym-1163706"></a>

## FAnalyticsProviderET::OnAnalyticsEventQueued

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 160 · function

```
FOnAnalyticsEventQueued & FAnalyticsProviderET::OnAnalyticsEventQueued()
```

Границы Ctags · строки 160–160

```
160 Возвращает OnAnalyticsEventQueuedDelegate
```

<a id="sym-1163707"></a>

## FAnalyticsProviderET::~FAnalyticsProviderET

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 162 · prototype

```
FAnalyticsProviderET::~FAnalyticsProviderET()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163719)

<a id="sym-1163708"></a>

## FAnalyticsProviderET::GetConfig

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 164 · function

```
const FAnalyticsET::Config & FAnalyticsProviderET::GetConfig() const
```

Границы Ctags · строки 164–164

```
164 Возвращает Config
```

<a id="sym-1163709"></a>

## FAnalyticsProviderET::ExecuteRequest

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 167 · prototype

```
void FAnalyticsProviderET::ExecuteRequest(TArray<uint8> & Payload,OUT int32 & PayloadSize,OUT int32 & EventCount,EAnalyticsRecordEventMode Mode)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163724)

<a id="sym-1163710"></a>

## FAnalyticsProviderET::SendImmediately

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 168 · prototype

```
void FAnalyticsProviderET::SendImmediately(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163725)

<a id="sym-1163711"></a>

## FAnalyticsProviderET::FlushEventsOnce

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 169 · prototype

```
void FAnalyticsProviderET::FlushEventsOnce()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163726)

<a id="sym-1163712"></a>

## FAnalyticsProviderET::FlushEventLegacy

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 170 · prototype

```
void FAnalyticsProviderET::FlushEventLegacy(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163748)

<a id="sym-1163713"></a>

## FAnalyticsProviderET::IsActingAsNullProvider

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 171 · function

```
bool FAnalyticsProviderET::IsActingAsNullProvider() const
```

Возвращает результат Config.APIServerET.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–176

```
175 Возвращает Config.APIServerET.IsEmpty()
```

<a id="sym-1163714"></a>

## FAnalyticsProviderET::CreateRequest

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 179 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FAnalyticsProviderET::CreateRequest(EAnalyticsRecordEventMode Mode=EAnalyticsRecordEventMode::Cached)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163722)

Комментарий исходника

```
Create a request utilizing HttpRetry domains
```

<a id="sym-1163715"></a>

## FAnalyticsProviderET::EventRequestComplete

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 209 · prototype

```
void FAnalyticsProviderET::EventRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163741)

Комментарий исходника

```
Delegate called when an event Http request completes
```

<a id="sym-1163716"></a>

## FAnalyticsET::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 222 · function

```
TSharedPtr<IAnalyticsProviderET> FAnalyticsET::CreateAnalyticsProvider(const Config & ConfigValues) const
```

AST · строки 222–238

```
224 Ветка препроцессора — #ifdef DISABLE_ANALYTICS_PROVIDER
226   Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider is disabled in this configuration.")
227   Возвращает NULL
228   Ветка препроцессора — #else
230     Если (ConfigValues.APIKeyET.IsEmpty())
232       Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider config not contain required parameter %ls", *Config::GetKeyNameForAPIKey())
233       Возвращает NULL
235     Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
236     Возвращает MakeShared<FAnalyticsProviderET>(ConfigValues)
```

<a id="sym-1163717"></a>

## FAnalyticsProviderET::FAnalyticsProviderET

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 243 · function

```
FAnalyticsProviderET::FAnalyticsProviderET(const FAnalyticsET::Config & ConfigValues)
```

AST · строки 243–341

```
244 Инициализирует — : bSessionInProgress(false) , Config(ConfigValues) , FlushIntervalSec(ConfigValues.FlushIntervalSec < 0 ? DefaultFlushIntervalSec : ConfigValues.FlushIntervalSec) , bShouldCacheEvents(true) , NextEventFlushTime(FPlatformTime::Seconds() + FlushIntervalSec) , bInDestructor(false) // avoid preallocating space if we are using the legacy protocol. , EventCache(ConfigValues.MaximumPayloadSize, ConfigValues.UseLegacyProtocol ? 0 : ConfigValues.PreallocatedPayloadSize)
253 Если (Config.APIKeyET.IsEmpty())
255   Вызывает UE_LOGF(LogAnalytics, Fatal, "AnalyticsET: APIKey (%ls) cannot be empty!", *Config.APIKeyET)
259 Объявляет — uint32 RetryLimitCount = ConfigValues.AltAPIServersET.Num();
261 Записывает в HttpRetryManager значение MakeShared<FHttpRetrySystem::FManager>( FHttpRetrySystem::FRetryLimitCountSetting(RetryLimitCount), FHttpRetrySystem::FRetryTimeoutRelativeSecondsSetting() )
267 Если (RetryLimitCount > 0)
269   Объявляет — TArray<FString> TmpAltAPIServers = ConfigValues.AltAPIServersET;
271   Объявляет — FString DefaultUrlDomain = FPlatformHttp::GetUrlDomain(Config.APIServerET);
272   Если (!TmpAltAPIServers.Contains(DefaultUrlDomain))
274     Вызывает TmpAltAPIServers.Insert(DefaultUrlDomain, 0)
277   Записывает в RetryServers значение MakeShared<FHttpRetrySystem::FRetryDomains, ESPMode::ThreadSafe>(MoveTemp(TmpAltAPIServers))
280 Объявляет — const bool bTestingMode = FParse::Param(FCommandLine::Get(), TEXT("TELEMETRYTESTING"));
281 Если (bTestingMode)
283   Вызывает UE_SET_LOG_VERBOSITY(LogAnalytics, VeryVerbose)
284   Записывает в bShouldCacheEvents значение false
288 Объявляет — bool bForceDisableCaching = FParse::Param(FCommandLine::Get(), TEXT("ANALYTICSDISABLECACHING"));
289 Если (bForceDisableCaching)
291   Вызывает UE_SET_LOG_VERBOSITY(LogAnalytics, VeryVerbose)
292   Записывает в bShouldCacheEvents значение false
295 Вызывает UE_LOGF(LogAnalytics, Verbose, "[%ls] Initializing ET Analytics provider", *Config.APIKeyET)
298 Объявляет — FString ConfigAppVersion = ConfigValues.AppVersionET;
300 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ANALYTICSAPPVERSION="), ConfigAppVersion, false)
301 Записывает в Config.AppVersionET значение ConfigAppVersion.IsEmpty() ? FString(FApp::GetBuildVersion()) : ConfigAppVersion.Replace(TEXT("%VERSION%"), FApp::GetBuildVersion(), ESearchCase::CaseSensitive)
305 Если (Config.APIEndpointET.IsEmpty())
307   Записывает в Config.APIEndpointET значение FAnalyticsET::Config::GetDefaultAPIEndpoint()
310 Если (Config.APIServerET.IsEmpty())
312   Вызывает UE_LOGF(LogAnalytics, Warning, "AnalyticsET: APIServerET is empty for APIKey (%ls), creating as a NULL provider!", *Config.APIKeyET)
315 Ветка препроцессора — #if !UE_HTTP_SUPPORT_UNIX_SOCKET
316   Если (!Config.APIUnixSocketPathET.IsEmpty())
318     Вызывает UE_LOGF(LogAnalytics, Warning, "[%ls] Specified UnixSocketPath '%ls' but that is not supported on this platform", *Config.APIKeyET, *Config.APIUnixSocketPathET)
323 Если (!Config.UseLegacyProtocol)
325   Записывает в Config.AppEnvironment значение ConfigValues.AppEnvironment.IsEmpty() ? FAnalyticsET::Config::GetDefaultAppEnvironment() : ConfigValues.AppEnvironment
328   Записывает в Config.UploadType значение ConfigValues.UploadType.IsEmpty() ? FAnalyticsET::Config::GetDefaultUploadType() : ConfigValues.UploadType
334 Ветка препроцессора — #if !UE_BUILD_SHIPPING
335   Объявляет — FString ConfigUserID;
336   Если (FParse::Value(FCommandLine::Get(), TEXT("ANALYTICSUSERID="), ConfigUserID, false))
338     Вызывает SetUserID(ConfigUserID)
```

<a id="sym-1163718"></a>

## FAnalyticsProviderET::Tick

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 343 · function

```
bool FAnalyticsProviderET::Tick(float DeltaSeconds)
```

AST · строки 343–385

```
345 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
346 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAnalyticsProviderET_Tick)
350 Объявляет — FAnalyticsProviderETEventCache::Lock EventCacheLock(EventCache);
353 Объявляет — const double Now = FPlatformTime::Seconds();
359 Объявляет — static uint64 LastFrameCounterFlushed = 0;
361 Объявляет — const bool bHadFlushesQueued = EventCache.HasFlushesQueued();
362 Объявляет — const bool bShouldFlush = bHadFlushesQueued || (EventCache.CanFlush() && Now >= NextEventFlushTime);
364 Если (bShouldFlush)
366   Если (GFrameCounter == LastFrameCounterFlushed && AnalyticsProviderETCvars::PreventMultipleFlushesInOneFrame)
368     Вызывает UE_LOGF(LogAnalytics, Verbose, "[%ls] Tried to flush, but another analytics provider has already flushed this frame. Deferring until next frame.", *Config.APIKeyET)
370   Иначе
373     Вызывает FlushEventsOnce()
374     Записывает в LastFrameCounterFlushed значение GFrameCounter
377     Если (!bHadFlushesQueued && Now >= NextEventFlushTime)
379       Объявляет — const double Multiplier = FMath::Floor((Now - NextEventFlushTime) / FlushIntervalSec) + 1.;
380       Обновляет NextEventFlushTime операцией += с Multiplier * FlushIntervalSec
384 Возвращает true
```

<a id="sym-1163719"></a>

## FAnalyticsProviderET::~FAnalyticsProviderET

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 387 · function

```
FAnalyticsProviderET::~FAnalyticsProviderET()
```

AST · строки 387–391

```
389 Записывает в bInDestructor значение true
390 Вызывает EndSession()
```

<a id="sym-1163720"></a>

## FAnalyticsProviderET::StartSession

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 393 · function

```
bool FAnalyticsProviderET::StartSession(FString InSessionID,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 393–411

```
395 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
396 Вызывает UE_LOGF(LogAnalytics, Display, "[%ls] AnalyticsET::StartSession ( APIServer = %ls%ls. AppVersion = %ls )", *Config.APIKeyET, *Config.APIServerET, *Config.APIEndpointET, *Config.AppVersionET)
399 Если (bSessionInProgress)
401   Вызывает EndSession()
403 Записывает в SessionID значение MoveTemp(InSessionID)
405 Объявляет — TArray<FAnalyticsEventAttribute> AttributesWithPlatform = Attributes;
406 Вызывает AttributesWithPlatform.Emplace(TEXT("Platform"), FString(FPlatformProperties::IniPlatformName()))
408 Вызывает RecordEvent(TEXT("SessionStart"), AttributesWithPlatform)
409 Записывает в bSessionInProgress значение true
410 Возвращает bSessionInProgress
```

<a id="sym-1163721"></a>

## FAnalyticsProviderET::EndSession

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 416 · function

```
void FAnalyticsProviderET::EndSession()
```

AST · строки 416–429

```
418 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
419 Если (bSessionInProgress)
421   Вызывает RecordEvent(TEXT("SessionEnd"), TArray<FAnalyticsEventAttribute>())
422   Вызывает UE_LOGF(LogAnalytics, Display, "[%ls] AnalyticsET::EndSession", *Config.APIKeyET)
425 Вызывает FlushEvents()
426 Вызывает SessionID.Empty()
428 Записывает в bSessionInProgress значение false
```

<a id="sym-1163722"></a>

## FAnalyticsProviderET::CreateRequest

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 431 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FAnalyticsProviderET::CreateRequest(EAnalyticsRecordEventMode Mode)
```

AST · строки 431–458

```
433 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
434 Если (!ensure(FModuleManager::Get().IsModuleLoaded("HTTP")))
436   Вызывает UE_LOGF(LogAnalytics, Display, "[%ls] ET Analytics provider tried to create a new HTTP request when HTTP was shutdown", *Config.APIKeyET)
440 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = HttpRetryManager->CreateRequest(FHttpRetrySystem::FRetryLimitCountSetting(), FHttpRetrySystem::FRetryTimeoutRelativeSecondsSetting(), FHttpRetrySystem::FRetryResponseCodes(), FHttpRetrySystem::FRetryVerbs(), RetryServers, FHttpRetrySystem::FRetryLimitCountSetting(), FHttpRetrySystem::FExponentialBackoffCurve());
447 Перебор — for (const TPair<FString, FString>& HttpHeader : HttpHeaders)
449   Вызывает HttpRequest->SetHeader(HttpHeader.Key, HttpHeader.Value)
452 Если (Mode == EAnalyticsRecordEventMode::Immediate)
454   Вызывает HttpRequest->SetOption(HttpRequestOptions::RequestMode, LexToString(EHttpRequestMode::ImmediateRequest))
457 Возвращает HttpRequest
```

<a id="sym-1163723"></a>

## FAnalyticsProviderET::FlushEvents

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 460 · function

```
void FAnalyticsProviderET::FlushEvents()
```

AST · строки 460–474

```
462 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
473 Операция — ;
```

<a id="sym-1163724"></a>

## FAnalyticsProviderET::ExecuteRequest

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 476 · function

```
void FAnalyticsProviderET::ExecuteRequest(TArray<uint8> & Payload,OUT int32 & PayloadSize,OUT int32 & EventCount,EAnalyticsRecordEventMode Mode)
```

AST · строки 476–534

```
478 Записывает в EventCount значение 0
479 Записывает в PayloadSize значение 0
482 Объявляет — FString URLPath = Config.APIEndpointET;
483 Обновляет URLPath операцией += с TEXT("?SessionID=") + FPlatformHttp::UrlEncode(SessionID)
484 Обновляет URLPath операцией += с TEXT("&AppID=") + FPlatformHttp::UrlEncode(Config.APIKeyET)
485 Обновляет URLPath операцией += с TEXT("&AppVersion=") + FPlatformHttp::UrlEncode(Config.AppVersionET)
486 Обновляет URLPath операцией += с TEXT("&UserID=") + FPlatformHttp::UrlEncode(UserID)
487 Обновляет URLPath операцией += с TEXT("&AppEnvironment=") + FPlatformHttp::UrlEncode(Config.AppEnvironment)
488 Обновляет URLPath операцией += с TEXT("&UploadType=") + FPlatformHttp::UrlEncode(Config.UploadType)
489 Записывает в PayloadSize значение URLPath.Len() + Payload.Num()
493 Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "[%ls] AnalyticsET URL:%ls?SessionID=%ls&AppID=%ls&AppVersion=%ls&UserID=%ls&AppEnvironment=%ls&UploadType=%ls. Payload:%.*s", *Config.APIKeyET, *Config.APIEndpointET, *SessionID, *Config.APIKeyET, *Config.AppVersionET, *UserID, *Config.AppEnvironment, *Config.UploadType, Payload.Num(), reinterpret_cast<FGenericPlatformTypes::UTF8CHAR*>(Payload.GetData()))
505 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FlushEventsHttpRequest)
508 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = CreateRequest(Mode);
509 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
512 Вызывает HttpRequest->SetHeader(TEXT("User-Agent"), UserAgentCache.GetUserAgent())
513 Вызывает HttpRequest->SetURL(Config.APIServerET / URLPath)
514 Вызывает HttpRequest->SetVerb(TEXT("POST"))
515 Вызывает HttpRequest->SetContent(MoveTemp(Payload))
517 Ветка препроцессора — #if UE_HTTP_SUPPORT_UNIX_SOCKET
518   Если (!Config.APIUnixSocketPathET.IsEmpty())
520     Вызывает HttpRequest->SetOption(HttpRequestOptions::UnixSocketPath, Config.APIUnixSocketPathET)
525 Если (!bInDestructor)
527   Вызывает HttpRequest->OnProcessRequestComplete().BindSP(this, &FAnalyticsProviderET::EventRequestComplete)
530 Вызывает OnPreAnalyticsEventProcessedDelegate.Broadcast(HttpRequest)
532 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-1163725"></a>

## FAnalyticsProviderET::SendImmediately

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 536 · function

```
void FAnalyticsProviderET::SendImmediately(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 536–554

```
538 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
540 Если (ensure(FModuleManager::Get().IsModuleLoaded("HTTP")))
542   Объявляет — TArray<uint8> Payload = EventCache.CreateImmediatePayload(EventName, Attributes);
544   Объявляет — int32 PayloadSize = 0;
545   Объявляет — int32 EventCount = 0;
546   Вызывает ExecuteRequest(Payload, PayloadSize, EventCount, EAnalyticsRecordEventMode::Immediate)
548 Иначе
552   Вызывает RecordEvent(CopyTemp(EventName), Attributes, EAnalyticsRecordEventMode::Cached)
```

<a id="sym-1163726"></a>

## FAnalyticsProviderET::FlushEventsOnce

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 556 · function

```
void FAnalyticsProviderET::FlushEventsOnce()
```

AST · строки 556–582

```
559 Если (!ensure(!AutoRTFM::IsClosed()))
561   Завершает вызов без значения
564 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
566 Если (!EventCache.CanFlush())
568   Завершает вызов без значения
571 Вызывает ANALYTICS_FLUSH_TRACKING_BEGIN()
572 Объявляет — int EventCount = 0;
573 Объявляет — int PayloadSize = 0;
575 Если (ensure(FModuleManager::Get().IsModuleLoaded("HTTP")))
577   Объявляет — TArray<uint8> Payload = EventCache.FlushCacheUTF8();
579   Вызывает ExecuteRequest(Payload, PayloadSize, EventCount, EAnalyticsRecordEventMode::Cached)
581 Вызывает ANALYTICS_FLUSH_TRACKING_END(PayloadSize, EventCount)
```

<a id="sym-1163727"></a>

## FAnalyticsProviderET::SetAppID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 584 · function

```
void FAnalyticsProviderET::SetAppID(FString && InAppID)
```

AST · строки 584–592

```
586 Если (Config.APIKeyET != InAppID)
589   Вызывает FlushEvents()
590   Записывает в Config.APIKeyET значение MoveTemp(InAppID)
```

<a id="sym-1163728"></a>

## FAnalyticsProviderET::SetAppVersion

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 594 · function

```
void FAnalyticsProviderET::SetAppVersion(FString && InAppVersion)
```

AST · строки 594–608

```
597 Записывает в InAppVersion значение InAppVersion.IsEmpty() ? FString(FApp::GetBuildVersion()) : InAppVersion.Replace(TEXT("%VERSION%"), FApp::GetBuildVersion(), ESearchCase::CaseSensitive)
601 Если (Config.AppVersionET != InAppVersion)
603   Вызывает UE_LOGF(LogAnalytics, Log, "[%ls] Updating AppVersion to %ls from old value of %ls", *Config.APIKeyET, *InAppVersion, *Config.AppVersionET)
605   Вызывает FlushEvents()
606   Записывает в Config.AppVersionET значение MoveTemp(InAppVersion)
```

<a id="sym-1163729"></a>

## FAnalyticsProviderET::SetUserID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 610 · function

```
void FAnalyticsProviderET::SetUserID(const FString & InUserID)
```

AST · строки 610–624

```
613 Если (!FParse::Value(FCommandLine::Get(), TEXT("ANALYTICSUSERID="), UserID, false))
615   Вызывает UE_LOGF(LogAnalytics, Log, "[%ls] SetUserId %ls", *Config.APIKeyET, *InUserID)
617   Вызывает FlushEvents()
618   Записывает в UserID значение InUserID
620 Иначе
620   Если (UserID != InUserID)
622     Вызывает UE_LOGF(LogAnalytics, Log, "[%ls] Overriding SetUserId %ls with cmdline UserId of %ls.", *Config.APIKeyET, *InUserID, *UserID)
```

<a id="sym-1163730"></a>

## FAnalyticsProviderET::GetUserID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 626 · function

```
FString FAnalyticsProviderET::GetUserID() const
```

AST · строки 626–629

```
628 Возвращает UserID
```

<a id="sym-1163731"></a>

## FAnalyticsProviderET::GetSessionID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 631 · function

```
FString FAnalyticsProviderET::GetSessionID() const
```

AST · строки 631–634

```
633 Возвращает SessionID
```

<a id="sym-1163732"></a>

## FAnalyticsProviderET::SetSessionID

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 636 · function

```
bool FAnalyticsProviderET::SetSessionID(const FString & InSessionID)
```

AST · строки 636–646

```
638 Если (SessionID != InSessionID)
641   Вызывает FlushEvents()
642   Записывает в SessionID значение InSessionID
643   Вызывает UE_LOGF(LogAnalytics, Log, "[%ls] Forcing SessionID to %ls.", *Config.APIKeyET, *SessionID)
645 Возвращает true
```

<a id="sym-1163733"></a>

## FAnalyticsProviderET::ShouldRecordEvent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 648 · function

```
bool FAnalyticsProviderET::ShouldRecordEvent(const FString & EventName) const
```

AST · строки 648–651

```
650 Возвращает !IsActingAsNullProvider() && (!ShouldRecordEventFunc || ShouldRecordEventFunc(*this, EventName))
```

<a id="sym-1163734"></a>

## FAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 653 · function

```
void FAnalyticsProviderET::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 653–658

```
655 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
657 Вызывает RecordEvent(MoveTemp(EventName), Attributes, EAnalyticsRecordEventMode::Cached)
```

<a id="sym-1163735"></a>

## FAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 660 · function

```
void FAnalyticsProviderET::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

AST · строки 660–725

```
663 Если (ShouldRecordEvent(EventName))
665   Объявляет — bool bQueueEvent = true;
666   Объявляет — const FAnalyticEventQueuedInfo AnalyticEventInfo = { Mode, EventName, Attributes };
673   Вызывает OnAnalyticsEventQueuedDelegate.Broadcast(bQueueEvent, AnalyticEventInfo)
675   Если (bQueueEvent)
677     Выбор ветви — switch (Mode)
679       Ветка EAnalyticsRecordEventMode::Cached
682         Перебор — for (const auto& Cb : EventRecordedCallbacks)
685           Вызывает Cb(EventName, Attributes, false)
688         Если (!Config.UseLegacyProtocol)
690           Вызывает EventCache.AddToCache(MoveTemp(EventName), Attributes)
693           Если (!bShouldCacheEvents)
695             Вызывает FlushEvents()
698         Иначе
700           Вызывает FlushEventLegacy(EventName, Attributes)
703         Выходит из ближайшего цикла или switch — break;
705       Ветка EAnalyticsRecordEventMode::Immediate
707         Вызывает SendImmediately(MoveTemp(EventName), Attributes)
709         Выходит из ближайшего цикла или switch — break;
711       Ветка default
712         Вызывает checkf(false, TEXT("Please, implement new modes here"))
713         Выходит из ближайшего цикла или switch — break;
716   Иначе
718     Вызывает UE_LOGF(LogAnalytics, Verbose, "Dropping Event %ls due to OnAnalyticsEventQueuedDelegate request.", *EventName)
721 Иначе
723   Вызывает UE_LOGF(LogAnalytics, Verbose, "Ignoring event named '%ls' due to ShouldRecordEvent check", *EventName)
```

<a id="sym-1163736"></a>

## FAnalyticsProviderET::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 727 · function

```
void FAnalyticsProviderET::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

AST · строки 727–730

```
729 Вызывает EventCache.SetDefaultAttributes(MoveTemp(Attributes))
```

<a id="sym-1163737"></a>

## FAnalyticsProviderET::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 732 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderET::GetDefaultEventAttributesSafe() const
```

Возвращает результат EventCache.GetDefaultAttributes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает EventCache.GetDefaultAttributes()
```

<a id="sym-1163738"></a>

## FAnalyticsProviderET::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 737 · function

```
int32 FAnalyticsProviderET::GetDefaultEventAttributeCount() const
```

Возвращает результат EventCache.GetDefaultAttributeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает EventCache.GetDefaultAttributeCount()
```

<a id="sym-1163739"></a>

## FAnalyticsProviderET::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 743 · function

```
FAnalyticsEventAttribute FAnalyticsProviderET::GetDefaultEventAttribute(int AttributeIndex) const
```

Возвращает результат EventCache.GetDefaultAttribute с аргументами AttributeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает EventCache.GetDefaultAttribute(AttributeIndex)
```

<a id="sym-1163740"></a>

## FAnalyticsProviderET::SetEventCallback

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 748 · function

```
void FAnalyticsProviderET::SetEventCallback(const OnEventRecorded & Callback)
```

Передаёт управление EventRecordedCallbacks.Add с аргументами Callback. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает EventRecordedCallbacks.Add(Callback)
```

<a id="sym-1163741"></a>

## FAnalyticsProviderET::EventRequestComplete

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 753 · function

```
void FAnalyticsProviderET::EventRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool)
```

AST · строки 753–769

```
756 Объявляет — bool bEventsDelivered = false;
757 Если (HttpResponse.IsValid())
759   Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "[%ls] ET response for [%ls]. Code: %d. Payload: %ls", *Config.APIKeyET, *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *HttpResponse->GetContentAsString())
760   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
762     Записывает в bEventsDelivered значение true
765 Иначе
767   Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "[%ls] ET response for [%ls]. No response", *Config.APIKeyET, *HttpRequest->GetURL())
```

<a id="sym-1163742"></a>

## FAnalyticsProviderET::SetUrlDomain

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 771 · function

```
void FAnalyticsProviderET::SetUrlDomain(const FString & Domain,const TArray<FString> & AltDomains)
```

AST · строки 771–817

```
774 Если (Config.APIServerET == Domain && Config.AltAPIServersET == AltDomains)
776   Завершает вызов без значения
778 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
781 Вызывает FlushEvents()
783 Записывает в Config.APIServerET значение Domain
784 Записывает в Config.AltAPIServersET значение AltDomains
787 Объявляет — uint32 RetryLimitCount = AltDomains.Num();
789 Вызывает HttpRetryManager->SetDefaultRetryLimit(RetryLimitCount)
791 Объявляет — TArray<FString> TmpAltAPIServers = AltDomains;
794 Если (RetryLimitCount > 0)
796   Объявляет — FString DefaultUrlDomain = FPlatformHttp::GetUrlDomain(Config.APIServerET);
797   Если (!TmpAltAPIServers.Contains(DefaultUrlDomain))
799     Вызывает TmpAltAPIServers.Insert(DefaultUrlDomain, 0)
802   Записывает в RetryServers значение MakeShared<FHttpRetrySystem::FRetryDomains, ESPMode::ThreadSafe>(MoveTemp(TmpAltAPIServers))
804 Иначе
806   Вызывает RetryServers.Reset()
809 Если (Config.APIServerET.IsEmpty())
811   Вызывает UE_LOGF(LogAnalytics, Warning, "AnalyticsET: APIServerET is empty for APIKey (%ls), converting to a NULL provider!", *Config.APIKeyET)
813 Иначе
815   Вызывает UE_LOGF(LogAnalytics, Log, "AnalyticsET: Set APIServerET to %ls", *Config.APIServerET)
```

<a id="sym-1163743"></a>

## FAnalyticsProviderET::SetUrlPath

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 819 · function

```
void FAnalyticsProviderET::SetUrlPath(const FString & Path)
```

AST · строки 819–832

```
822 Если (Config.APIEndpointET == Path)
824   Завершает вызов без значения
826 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
829 Вызывает FlushEvents()
831 Записывает в Config.APIEndpointET значение Path
```

<a id="sym-1163744"></a>

## FAnalyticsProviderET::SetHeader

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 834 · function

```
void FAnalyticsProviderET::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

AST · строки 834–845

```
836 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
837 Если (HeaderValue.IsEmpty())
839   Вызывает HttpHeaders.Remove(HeaderName)
841 Иначе
843   Вызывает HttpHeaders.Emplace(HeaderName, HeaderValue)
```

<a id="sym-1163745"></a>

## FAnalyticsProviderET::BlockUntilFlushed

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 847 · function

```
void FAnalyticsProviderET::BlockUntilFlushed(float InTimeoutSec)
```

AST · строки 847–852

```
849 Вызывает LLM_SCOPE_BYNAME(TEXT("Analytics"))
850 Вызывает FlushEvents()
851 Вызывает HttpRetryManager->BlockUntilFlushed(InTimeoutSec)
```

<a id="sym-1163746"></a>

## FAnalyticsProviderET::SetShouldRecordEventFunc

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 854 · function

```
void FAnalyticsProviderET::SetShouldRecordEventFunc(const ShouldRecordEventFunction & InShouldRecordEventFunc)
```

Выполняет присваивание ShouldRecordEventFunc из InShouldRecordEventFunc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 854–857

```
856 Записывает в ShouldRecordEventFunc значение InShouldRecordEventFunc
```

<a id="sym-1163747"></a>

## AnalyticsProviderETFlushEventLegacyHelper

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 859 · function

```
void AnalyticsProviderETFlushEventLegacyHelper(FString & EventParams,int PayloadNdx,const FAnalyticsEventAttribute & Attribute)
```

AST · строки 859–866

```
861 Обновляет EventParams операцией += с FString::Printf(TEXT("&AttributeName%d=%s&AttributeValue%d=%s"), PayloadNdx, *FPlatformHttp::UrlEncode(Attribute.GetName()), PayloadNdx, *FPlatformHttp::UrlEncode(Attribute.GetValue()))
```

<a id="sym-1163748"></a>

## FAnalyticsProviderET::FlushEventLegacy

Source/Runtime/Analytics/AnalyticsET/Private/IAnalyticsProviderET.cpp, строка 868 · function

```
void FAnalyticsProviderET::FlushEventLegacy(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 868–934

```
872 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, EventName = EventName, Attributes = Attributes)
933 Операция — ;
```

<a id="sym-1163749"></a>

## FDummyAnalyticsSummarySender::SendSessionSummary

Source/Runtime/Analytics/AnalyticsET/Private/Tests/AnalyticsSessionSummaryManagerTests.cpp, строка 22 · function

```
bool FDummyAnalyticsSummarySender::SendSessionSummary(const FString & InUserId,const FString & InAppId,const FString & InAppVersion,const FString & InSessionId,const TArray<FAnalyticsEventAttribute> & InProperties)
```

AST · строки 22–31

```
24 Записывает в UserId значение InUserId
25 Записывает в AppId значение InAppId
26 Записывает в AppVersion значение InAppVersion
27 Записывает в SessionId значение InSessionId
28 Записывает в Properties значение InProperties
29 Записывает в bReportSent значение true
30 Возвращает true
```

<a id="sym-1163750"></a>

## FAnalyticsSessionSummaryManagerAutomationTest::RunTest

Source/Runtime/Analytics/AnalyticsET/Private/Tests/AnalyticsSessionSummaryManagerTests.cpp, строка 41 · function

```
bool FAnalyticsSessionSummaryManagerAutomationTest::RunTest(const FString & Parameters)
```

AST · строки 41–137

```
43 Объявляет — const FString PrincipalProcessName = "DummyPrincipal";
44 Объявляет — const FString SubsidiaryProcessName = "DummySubsidiary";
45 Объявляет — const FString ProcessGroupId = FGuid::NewGuid().ToString(EGuidFormats::Digits);
46 Объявляет — const FString PrincipalProcessUserId = "DummyUserId";
47 Объявляет — const FString PrincipalProcessAppId = "DummyAppId";
48 Объявляет — const FString PrincipalProcessAppVersion = "DummyAppVersion";
49 Объявляет — const FString PrincipalProcessSessionId = FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensInBraces);
50 Объявляет — const FString SavedDir = FPaths::AutomationTransientDir() / TEXT("AnalyticsTest");
52 Вызывает IFileManager::Get().MakeDirectory(*SavedDir, /*Tree*/true)
55 Объявляет — const TAnalyticsProperty<bool> DelayedSendProp = TEXT("DelayedSend");
56 Объявляет — const TAnalyticsProperty<FString> SessionIdProp = TEXT("SessionId");
57 Объявляет — const TAnalyticsProperty<FString> SentFromProp = TEXT("SentFrom");
59 Объявляет — const TAnalyticsProperty<int32> Prop1 = TEXT("Prop1");
60 Объявляет — const int32 Prop1Value = 42;
62 Объявляет — const TAnalyticsProperty<int64> Prop2 = TEXT("Prop2");
63 Объявляет — const int32 Prop2Value = 84;
70 Объявляет — FAnalyticsSessionSummaryManager PrincipalManager(PrincipalProcessName, ProcessGroupId, PrincipalProcessUserId, PrincipalProcessAppId, PrincipalProcessAppVersion, PrincipalProcessSessionId, SavedDir);
73 Объявляет — TSharedPtr<FDummyAnalyticsSummarySender> SummarySender = MakeShared<FDummyAnalyticsSummarySender>();
74 Вызывает PrincipalManager.SetSender(StaticCastSharedPtr<IAnalyticsSessionSummarySender>(SummarySender))
77 Объявляет — TSharedPtr<IAnalyticsPropertyStore> PropertyStore = PrincipalManager.MakeStore(/*Capacity*/1024);
78 Вызывает check(PropertyStore)
81 Вызывает Prop1.Set(PropertyStore.Get(), Prop1Value)
82 Вызывает PropertyStore->Flush()
83 Вызывает PropertyStore.Reset()
86 Вызывает PrincipalManager.Shutdown()
89 Вызывает check(SummarySender->UserId == PrincipalProcessUserId)
90 Вызывает check(SummarySender->AppId == PrincipalProcessAppId)
91 Вызывает check(SummarySender->AppVersion == PrincipalProcessAppVersion)
92 Вызывает check(SummarySender->SessionId == PrincipalProcessSessionId)
95 Вызывает check(SummarySender->Properties.FindByPredicate([&](const FAnalyticsEventAttribute& Attr) { return Attr.GetName() == DelayedSendProp.Key; })->GetValue() == LexToString(false))
96 Вызывает check(SummarySender->Properties.FindByPredicate([&](const FAnalyticsEventAttribute& Attr) { return Attr.GetName() == SessionIdProp.Key; })->GetValue() == PrincipalProcessSessionId)
97 Вызывает check(SummarySender->Properties.FindByPredicate([&](const FAnalyticsEventAttribute& Attr) { return Attr.GetName() == SentFromProp.Key; })->GetValue() == PrincipalProcessName)
100 Вызывает check(SummarySender->Properties.FindByPredicate([&](const FAnalyticsEventAttribute& Attr) { return Attr.GetName() == Prop1.Key; })->GetValue() == LexToString(Prop1Value))
108 Объявляет — FAnalyticsSessionSummaryManager PrincipalManager(PrincipalProcessName, ProcessGroupId, PrincipalProcessUserId, PrincipalProcessAppId, PrincipalProcessAppVersion, PrincipalProcessSessionId, SavedDir);
111 Объявляет — TSharedPtr<FDummyAnalyticsSummarySender> PrincipalSender = MakeShared<FDummyAnalyticsSummarySender>();
112 Вызывает PrincipalManager.SetSender(StaticCastSharedPtr<IAnalyticsSessionSummarySender>(PrincipalSender))
115 Объявляет — TSharedPtr<IAnalyticsPropertyStore> PrincipalStore = PrincipalManager.MakeStore(/*Capacity*/1024);
116 Вызывает check(PrincipalStore)
119 Вызывает Prop1.Set(PrincipalStore.Get(), Prop1Value)
122 Вызывает PrincipalStore->Flush()
123 Вызывает PrincipalStore.Reset()
126 Вызывает PrincipalManager.Shutdown(/*bDiscard*/true)
129 Вызывает check(!PrincipalSender->bReportSent)
132 Объявляет — FString PropertyStorePathname = SavedDir / FString::Printf(TEXT("%s_%d_%d_%s"), *ProcessGroupId, FPlatformProcess::GetCurrentProcessId(), FPlatformProcess::GetCurrentProcessId(), *PrincipalProcessName);
133 Вызывает check(!IFileManager::Get().FileExists(*PropertyStorePathname))
136 Возвращает true
```

<a id="sym-1163751"></a>

## FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40102

Source/Runtime/Analytics/AnalyticsET/Private/Tests/AnalyticsSessionSummaryManagerTests.cpp, строка 95 · function

```
FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40102(const FAnalyticsEventAttribute& Attr)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [&]
95 Возвращает Attr.GetName() == DelayedSendProp.Key
```

<a id="sym-1163752"></a>

## FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40202

Source/Runtime/Analytics/AnalyticsET/Private/Tests/AnalyticsSessionSummaryManagerTests.cpp, строка 96 · function

```
FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40202(const FAnalyticsEventAttribute& Attr)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [&]
96 Возвращает Attr.GetName() == SessionIdProp.Key
```

<a id="sym-1163753"></a>

## FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40302

Source/Runtime/Analytics/AnalyticsET/Private/Tests/AnalyticsSessionSummaryManagerTests.cpp, строка 97 · function

```
FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40302(const FAnalyticsEventAttribute& Attr)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [&]
97 Возвращает Attr.GetName() == SentFromProp.Key
```

<a id="sym-1163754"></a>

## FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40402

Source/Runtime/Analytics/AnalyticsET/Private/Tests/AnalyticsSessionSummaryManagerTests.cpp, строка 100 · function

```
FAnalyticsSessionSummaryManagerAutomationTest::RunTest::__anonfce870c40402(const FAnalyticsEventAttribute& Attr)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&]
100 Возвращает Attr.GetName() == Prop1.Key
```

<a id="sym-1163755"></a>

## FAnalyticsET::Get

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 34 · function

```
FAnalyticsET & FAnalyticsET::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsET >( "AnalyticsET" )
```

<a id="sym-1163756"></a>

## FAnalyticsET::Config::Config

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 84 · prototype

```
FAnalyticsET::Config::Config()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163757"></a>

## FAnalyticsET::Config::Config

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 86 · function

```
FAnalyticsET::Config::Config(FString InAPIKeyET,FString InAPIServerET,FString InAppVersionET=FString (),bool InUseLegacyProtocol=false,FString InAppEnvironment=FString (),FString InUploadType=FString (),TArray<FString> InAltApiServers=TArray<FString> (),float InFlushIntervalSec=-1.f,int32 InMaximumPayloadSize=-1,int32 InPreallocatedPayloadSize=-1)
```

AST · строки 86–97

```
87 Инициализирует — : APIKeyET(MoveTemp(InAPIKeyET)) , APIServerET(MoveTemp(InAPIServerET)) , AltAPIServersET(MoveTemp(InAltApiServers)) , AppVersionET(MoveTemp(InAppVersionET)) , UseLegacyProtocol(InUseLegacyProtocol) , AppEnvironment(MoveTemp(InAppEnvironment)) , UploadType(MoveTemp(InUploadType)) , FlushIntervalSec(InFlushIntervalSec) , MaximumPayloadSize(InMaximumPayloadSize) , PreallocatedPayloadSize(InPreallocatedPayloadSize)
97 Пустое тело функции.
```

<a id="sym-1163758"></a>

## FAnalyticsET::Config::GetKeyNameForAPIKey

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 100 · function

```
FString FAnalyticsET::Config::GetKeyNameForAPIKey()
```

Возвращает результат TEXT с аргументами "APIKeyET". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает TEXT("APIKeyET")
```

<a id="sym-1163759"></a>

## FAnalyticsET::Config::GetKeyNameForAPIServer

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 102 · function

```
FString FAnalyticsET::Config::GetKeyNameForAPIServer()
```

Возвращает результат TEXT с аргументами "APIServerET". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает TEXT("APIServerET")
```

<a id="sym-1163760"></a>

## FAnalyticsET::Config::GetKeyNameForAPIEndpoint

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 104 · function

```
FString FAnalyticsET::Config::GetKeyNameForAPIEndpoint()
```

Возвращает результат TEXT с аргументами "APIEndpointET". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает TEXT("APIEndpointET")
```

<a id="sym-1163761"></a>

## FAnalyticsET::Config::GetKeyNameForAPIUnixSocketPath

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 106 · function

```
FString FAnalyticsET::Config::GetKeyNameForAPIUnixSocketPath()
```

Возвращает результат TEXT с аргументами "APIUnixSocketPathET". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает TEXT("APIUnixSocketPathET")
```

<a id="sym-1163762"></a>

## FAnalyticsET::Config::GetKeyNameForAppVersion

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 108 · function

```
FString FAnalyticsET::Config::GetKeyNameForAppVersion()
```

Возвращает результат TEXT с аргументами "AppVersionET". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает TEXT("AppVersionET")
```

<a id="sym-1163763"></a>

## FAnalyticsET::Config::GetKeyNameForUseLegacyProtocol

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 110 · function

```
FString FAnalyticsET::Config::GetKeyNameForUseLegacyProtocol()
```

Возвращает результат TEXT с аргументами "UseLegacyProtocol". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает TEXT("UseLegacyProtocol")
```

<a id="sym-1163764"></a>

## FAnalyticsET::Config::GetKeyNameForAppEnvironment

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 112 · function

```
FString FAnalyticsET::Config::GetKeyNameForAppEnvironment()
```

Возвращает результат TEXT с аргументами "AppEnvironment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает TEXT("AppEnvironment")
```

<a id="sym-1163765"></a>

## FAnalyticsET::Config::GetKeyNameForUploadType

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 114 · function

```
FString FAnalyticsET::Config::GetKeyNameForUploadType()
```

Возвращает результат TEXT с аргументами "UploadType". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает TEXT("UploadType")
```

<a id="sym-1163766"></a>

## FAnalyticsET::Config::GetDefaultAppEnvironment

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 116 · function

```
FString FAnalyticsET::Config::GetDefaultAppEnvironment()
```

Возвращает результат TEXT с аргументами "datacollector-binary". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает TEXT("datacollector-binary")
```

<a id="sym-1163767"></a>

## FAnalyticsET::Config::GetDefaultUploadType

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 118 · function

```
FString FAnalyticsET::Config::GetDefaultUploadType()
```

Возвращает результат TEXT с аргументами "eteventstream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает TEXT("eteventstream")
```

<a id="sym-1163768"></a>

## FAnalyticsET::Config::GetDefaultAPIEndpoint

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 120 · function

```
FString FAnalyticsET::Config::GetDefaultAPIEndpoint()
```

Возвращает результат TEXT с аргументами "datarouter/api/v1/public/data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает TEXT("datarouter/api/v1/public/data")
```

<a id="sym-1163769"></a>

## FAnalyticsET::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 132 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsET::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163570)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-1163770"></a>

## FAnalyticsET::CreateAnalyticsProviderET

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 138 · prototype

```
TSharedPtr<IAnalyticsProviderET> FAnalyticsET::CreateAnalyticsProviderET(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163571)

Комментарий исходника

```
Construct an ET analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-1163771"></a>

## FAnalyticsET::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 144 · prototype

```
TSharedPtr<IAnalyticsProviderET> FAnalyticsET::CreateAnalyticsProvider(const Config & ConfigValues) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163716)

Комментарий исходника

```
Construct an ET analytics provider directly from a config object.
```

<a id="sym-1163772"></a>

## FAnalyticsET::StartupModule

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 147 · prototype

```
void FAnalyticsET::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163568)

<a id="sym-1163773"></a>

## FAnalyticsET::ShutdownModule

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsET.h, строка 148 · prototype

```
void FAnalyticsET::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163569)

<a id="sym-1163774"></a>

## FAnalyticsFlowTracker::FAnalyticsFlowTracker

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 14 · function

```
FAnalyticsFlowTracker::FAnalyticsFlowTracker()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1163775"></a>

## FAnalyticsFlowTracker::~FAnalyticsFlowTracker

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 15 · function

```
FAnalyticsFlowTracker::~FAnalyticsFlowTracker()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1163776"></a>

## FAnalyticsFlowTracker::SetProvider

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 18 · prototype

```
void FAnalyticsFlowTracker::SetProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163572)

Комментарий исходника

```
Sets the analytics provider for the flow tracker.
```

<a id="sym-1163777"></a>

## FAnalyticsFlowTracker::StartSession

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 21 · prototype

```
void FAnalyticsFlowTracker::StartSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163573)

Комментарий исходника

```
Begins a new flow tracking session. Will emit Flow and SubFlow events to the specified analytics provider
```

<a id="sym-1163778"></a>

## FAnalyticsFlowTracker::EndSession

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 24 · prototype

```
void FAnalyticsFlowTracker::EndSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163574)

Комментарий исходника

```
Ends all open Flows and SubFlows
```

<a id="sym-1163779"></a>

## FAnalyticsFlowTracker::StartFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 27 · prototype

```
FGuid FAnalyticsFlowTracker::StartFlow(const FName & FlowName)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163575)

Комментарий исходника

```
Start a new Flow, the existing flow context will be pushed onto a stack and the new flow will become the current context
```

<a id="sym-1163780"></a>

## FAnalyticsFlowTracker::EndFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 30 · prototype

```
bool FAnalyticsFlowTracker::EndFlow(bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163584)

Комментарий исходника

```
End the flow for the current context and pop the stack
```

<a id="sym-1163781"></a>

## FAnalyticsFlowTracker::EndFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 33 · prototype

```
bool FAnalyticsFlowTracker::EndFlow(const FName & FlowName,bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163583)

Комментарий исходника

```
End an existing flow by name
```

<a id="sym-1163782"></a>

## FAnalyticsFlowTracker::EndFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 36 · prototype

```
bool FAnalyticsFlowTracker::EndFlow(const FGuid & FlowGuid,bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163585)

Комментарий исходника

```
End an bool flow by GUID
```

<a id="sym-1163783"></a>

## FAnalyticsFlowTracker::StartSubFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 39 · prototype

```
FGuid FAnalyticsFlowTracker::StartSubFlow(const FName & SubFlowName)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163576)

Комментарий исходника

```
Start a new flow and add it to the current flow context
```

<a id="sym-1163784"></a>

## FAnalyticsFlowTracker::StartSubFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 42 · prototype

```
FGuid FAnalyticsFlowTracker::StartSubFlow(const FName & SubFlowName,const FGuid & FlowGuid)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163577)

Комментарий исходника

```
Start a new flow step and add it to a specific flow context by GUID
```

<a id="sym-1163785"></a>

## FAnalyticsFlowTracker::EndSubFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 45 · prototype

```
bool FAnalyticsFlowTracker::EndSubFlow(const FName & SubFlowName,bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163581)

Комментарий исходника

```
End an existing flow step by name
```

<a id="sym-1163786"></a>

## FAnalyticsFlowTracker::EndSubFlow

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 48 · prototype

```
bool FAnalyticsFlowTracker::EndSubFlow(const FGuid & SubFlowGuid,bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163580)

Комментарий исходника

```
End an existing flow step by GUID
```

<a id="sym-1163787"></a>

## FAnalyticsFlowTracker::EndFlowInternal

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 80 · prototype

```
bool FAnalyticsFlowTracker::EndFlowInternal(const FGuid & FlowGuid,bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163586)

<a id="sym-1163788"></a>

## FAnalyticsFlowTracker::StartSubFlowInternal

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 82 · prototype

```
FGuid FAnalyticsFlowTracker::StartSubFlowInternal(const FName & NewSubFlowName,const FGuid & FlowGuid)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163578)

<a id="sym-1163789"></a>

## FAnalyticsFlowTracker::EndSubFlowInternal

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsFlowTracker.h, строка 83 · prototype

```
bool FAnalyticsFlowTracker::EndSubFlowInternal(const FGuid & SubFlowGuid,bool bSuccess=true,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163579)

<a id="sym-1163790"></a>

## FAnalyticsProviderETEventCache::FAnalyticsProviderETEventCache

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 35 · prototype

```
FAnalyticsProviderETEventCache::FAnalyticsProviderETEventCache(int32 MaximumPayloadSize=-1,int32 InPreallocatedPayloadSize=-1)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163619)

Комментарий исходника

```
Default ctor.
@param InPreallocatedPayloadSize - size to preallocate the payload buffer to during init and after flushing. 
       If negative, will match the INI-configured MaximumPayloadSize. 
@param MaximumPayloadSize - size before a payload will be queued for flush. 
       This ensures that no payload ever gets too large. See AddToCache() and HasFlushesQueued() for details. 
       If negative, will use INI-configured value: Engine:[AnalyticsProviderETEventCache]MaximumPayloadSize, or 100KB if not configured.
```

<a id="sym-1163791"></a>

## FAnalyticsProviderETEventCache::AddToCache

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 41 · prototype

```
void FAnalyticsProviderETEventCache::AddToCache(FString EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163620)

Комментарий исходника

```
Adds a new event to the cache.
If the estimated payload size will increase beyond MaximumPayloadSize then a flush will be queued here. This will make HasFlushesQueued() == true.
```

<a id="sym-1163792"></a>

## FAnalyticsProviderETEventCache::AddToCache

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 42 · prototype

```
void FAnalyticsProviderETEventCache::AddToCache(FString EventName)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163621)

<a id="sym-1163793"></a>

## FAnalyticsProviderETEventCache::SetDefaultAttributes

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 49 · prototype

```
void FAnalyticsProviderETEventCache::SetDefaultAttributes(TArray<FAnalyticsEventAttribute> && DefaultAttributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163622)

Комментарий исходника

```
Sets an array of attributes that will automatically be appended to any event that is sent.
Logical effect is like adding them to all events before calling RecordEvent.
Practically, it is implemented much more efficiently from a storage and allocation perspective.
```

<a id="sym-1163794"></a>

## FAnalyticsProviderETEventCache::GetDefaultAttributes

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 54 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderETEventCache::GetDefaultAttributes() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163623)

Комментарий исходника

```
@return the current array of default attributes.
```

<a id="sym-1163795"></a>

## FAnalyticsProviderETEventCache::GetDefaultAttributeCount

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 59 · prototype

```
int32 FAnalyticsProviderETEventCache::GetDefaultAttributeCount() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163624)

Комментарий исходника

```
@return the number of default attributes are currently being applied.
```

<a id="sym-1163796"></a>

## FAnalyticsProviderETEventCache::GetDefaultAttribute

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 65 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderETEventCache::GetDefaultAttribute(int32 AttributeIndex) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163625)

Комментарий исходника

```
Range checking is not done, similar to TArray. Use GetDefaultAttributeCount() first!
@return one attribute of the default attributes so we don't have to copy the entire attribute array.
```

<a id="sym-1163797"></a>

## FAnalyticsProviderETEventCache::FlushCache

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 69 · prototype

```
FString FAnalyticsProviderETEventCache::FlushCache(SIZE_T * OutEventCount=nullptr)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163626)

Комментарий исходника

```
Flushes the cache as a string. This method is inefficient because we build up the array directly as UTF8. If nothing is cached, returns an empty string.
```

<a id="sym-1163798"></a>

## FAnalyticsProviderETEventCache::FlushCacheUTF8

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 72 · prototype

```
TArray<uint8> FAnalyticsProviderETEventCache::FlushCacheUTF8()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163627)

Комментарий исходника

```
Flushes the cache as a UTF8 char array. Returns a uint8 because that's what IHttpRequest prefers. If nothing is cached, returns an empty array.
```

<a id="sym-1163799"></a>

## FAnalyticsProviderETEventCache::CreateImmediatePayload

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 77 · prototype

```
TArray<uint8> FAnalyticsProviderETEventCache::CreateImmediatePayload(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163628)

Комментарий исходника

```
Creates a immediate payload with the existing default attributes
```

<a id="sym-1163800"></a>

## FAnalyticsProviderETEventCache::CanFlush

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 82 · prototype

```
bool FAnalyticsProviderETEventCache::CanFlush() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163631)

Комментарий исходника

```
Determines whether we have anything we need to flush, either a queued flush or existing events in the payload.
```

<a id="sym-1163801"></a>

## FAnalyticsProviderETEventCache::HasFlushesQueued

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 89 · prototype

```
bool FAnalyticsProviderETEventCache::HasFlushesQueued() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163632)

Комментарий исходника

```
Lets external code know that there are payloads queued for flush.
This happens when AddCache() calls cause the payload size to exceed MaxPayloadSize. 
Calling code needs to notice this and flush the queue.
```

<a id="sym-1163802"></a>

## FAnalyticsProviderETEventCache::GetNumCachedEvents

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 94 · prototype

```
int FAnalyticsProviderETEventCache::GetNumCachedEvents() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163633)

Комментарий исходника

```
Gets the number of cached events (doesn't include any flushes that are already queued for flush).
```

<a id="sym-1163803"></a>

## FAnalyticsProviderETEventCache::SetPreallocatedPayloadSize

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 100 · prototype

```
void FAnalyticsProviderETEventCache::SetPreallocatedPayloadSize(int32 InSetPreallocatedPayloadSize)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163634)

Комментарий исходника

```
Sets the preallocated payload size
@param InPreallocatedCacheSize size to preallocate the payload buffer to during init and after flushing. If negative, will match the INI-configured MaximumPayloadSize.
```

<a id="sym-1163804"></a>

## FAnalyticsProviderETEventCache::GetSetPreallocatedPayloadSize

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 103 · prototype

```
int32 FAnalyticsProviderETEventCache::GetSetPreallocatedPayloadSize() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163635)

Комментарий исходника

```
Gets the preallocated size of the payload buffer.
```

<a id="sym-1163805"></a>

## FAnalyticsProviderETEventCache::Lock::Lock

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 111 · function

```
UE_NODISCARD_CTOR FAnalyticsProviderETEventCache::Lock::Lock(FAnalyticsProviderETEventCache & EventCache)
```

Границы Ctags · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-1163806"></a>

## FAnalyticsProviderETEventCache::OnStartupModule

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 118 · prototype

```
void FAnalyticsProviderETEventCache::OnStartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163618)

<a id="sym-1163807"></a>

## FAnalyticsProviderETEventCache::QueueFlush

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 121 · prototype

```
void FAnalyticsProviderETEventCache::QueueFlush()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163629)

<a id="sym-1163808"></a>

## FAnalyticsProviderETEventCache::CloneForImmediateMode

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 123 · prototype

```
TSharedRef<FAnalyticsProviderETEventCache> FAnalyticsProviderETEventCache::CloneForImmediateMode() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163630)

<a id="sym-1163809"></a>

## FAnalyticsProviderETEventCache::FAnalyticsEventEntry::FAnalyticsEventEntry

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsProviderETEventCache.h, строка 141 · function

```
FAnalyticsProviderETEventCache::FAnalyticsEventEntry::FAnalyticsEventEntry(FString && InEventName,int32 InDateOffsetByteOffset,int32 InEventSizeChars)
```

AST · строки 141–146

```
142 Инициализирует — : EventName(MoveTemp(InEventName)) , TimeStamp(FDateTime::UtcNow()) , DateOffsetByteOffset(InDateOffsetByteOffset) , EventSizeChars(InEventSizeChars)
146 Пустое тело функции.
```

<a id="sym-1163810"></a>

## LexToString

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 37 · prototype

```
const TCHAR * LexToString(EAnalyticsSessionShutdownType ShutdownTypeCode)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163645)

Комментарий исходника

```
Converts the specified shutdown code to its string representation.
```

<a id="sym-1163811"></a>

## FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 71 · prototype

```
FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager(const FString & ProcessName,const FString & ProcessGroupId,const FString & UserId,const FString & AppId,const FString & AppVersion,const FString & SessionId,const FString & SavedDir=TEXT (""))
```

[Разбор связанной реализации](symbols-1164.md#sym-1163646)

Комментарий исходника

```
Constructs a manager for the principal process, usually the main application.
@param ProcessName The process tag name of the principal process. Ex. "Editor".
@param ProcessGroupId A unique ID shared by the principal and subsidiary processes. This is how information created by various processes is associated.
@param UserId The current analytics user ID. @see IAnalyticsProviderET
@param AppId The current application ID used by analytics to identify the application. @see IAnalyticsProviderET
@param AppVersion the current application version used by the analytics for this application. @see IAnalyticsProviderET
@param SessionId the current session ID assigned by the analytics. @see IAnalyticsProviderET
@param SavedDir The directory where files will be persisted. Should be the same for the principal and the subsidiary processes. If unspecified, the manager uses its internal default.
```

<a id="sym-1163812"></a>

## FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 80 · prototype

```
FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager(const FString & ProcessName,const FString & ProcessGroupId,uint32 PrincipalProcessId,const FString & SavedDir=TEXT (""))
```

[Разбор связанной реализации](symbols-1164.md#sym-1163647)

Комментарий исходника

```
Constructs a manager for a subsidiary process, usually a companion process that collects extra information on the behalf of the principal process.
@param ProcessName The process tag name of the subsidiary process. Ex. "CrashReportClient".
@param ProcessGroupId A unique ID shared by the principal and subsidiary processes. This is how information created by various processes is associated.
@param PrincipalProcessId The principal process ID to which this subsidiary process is associated.
@param SavedDir The directory where files will be persisted. Should be the same for the principal and the subsidiary processes. If unspecified, the manager uses its internal default.
```

<a id="sym-1163813"></a>

## FAnalyticsSessionSummaryManager::~FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 85 · prototype

```
FAnalyticsSessionSummaryManager::~FAnalyticsSessionSummaryManager()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163649)

Комментарий исходника

```
Destructor.
```

<a id="sym-1163814"></a>

## FAnalyticsSessionSummaryManager::Tick

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 90 · prototype

```
void FAnalyticsSessionSummaryManager::Tick()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163654)

Комментарий исходника

```
Discovers and salvages/sends/cleans up left over from previous execution(s), if any. Only the principal process can send left over sessions.
```

<a id="sym-1163815"></a>

## FAnalyticsSessionSummaryManager::MakeStore

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 98 · prototype

```
TSharedPtr<IAnalyticsPropertyStore> FAnalyticsSessionSummaryManager::MakeStore(uint32 InitialCapacity)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163650)

Комментарий исходника

```
Creates a new property store associated to this manager process group. The manager only sends an analytics session summary when all
collecting processes have closed their property store. Ensure to flush and release the store before calling the manager Shutdown() to
ensure the session is sent as soon a possible. Subsequent calls to MakeStore will increment an internal counter in the store's filename.
@param InitialCapacity The amount of space to reserve in the file.
```

<a id="sym-1163816"></a>

## FAnalyticsSessionSummaryManager::SetSender

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 107 · prototype

```
void FAnalyticsSessionSummaryManager::SetSender(TSharedPtr<IAnalyticsSessionSummarySender> Sender)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163651)

Комментарий исходника

```
Sets a summary sender to enable the manager to send sessions. If the sender is null, the sessions are not sent. If the
sender is set, the manager will periodically search and send pending sessions, usually the one left over from
processes that died unexpectedly. As a rule, the principal process is responsible to send the left over summary sessions
and a subsidiary process only sends the current sessions summary if it is the last process of the group to exit. The manager
deletes the session data while sending.
```

<a id="sym-1163817"></a>

## FAnalyticsSessionSummaryManager::SetUserId

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 113 · prototype

```
void FAnalyticsSessionSummaryManager::SetUserId(const FString & UserId)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163652)

Комментарий исходника

```
Sets a the user id used for reporting analytics. Allows for changing the application user after startup. Will set the user id on
all existing stores created from this session summary manager.
```

<a id="sym-1163818"></a>

## FAnalyticsSessionSummaryManager::Shutdown

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 122 · prototype

```
void FAnalyticsSessionSummaryManager::Shutdown(bool bDiscard=false)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163653)

Комментарий исходника

```
Shuts down and sends the session summaries that can be sent, if a sender is set. Remember to flush and discard the
property store returned by MakeStore() before shutting down to prevent delaying the report.
@param bDiscard Whether the current session is discarded or not. Discarded sessions are not sent.
@see SetSender()
@see MakeStore()
```

<a id="sym-1163819"></a>

## FAnalyticsSessionSummaryManager::CleanupExpiredFiles

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 129 · prototype

```
void FAnalyticsSessionSummaryManager::CleanupExpiredFiles(const FString & SavedDir=TEXT (""))
```

[Разбор связанной реализации](symbols-1164.md#sym-1163669)

Комментарий исходника

```
Cleans up all expired files that match the analytics session filename pattern. The manager automaticallly clean up if
it runs, but if the analytics is off and the manager is not instantiated anymore, some dead files can be left over.
@param SavedDir The directory used to save the analytic files. If unspecified, use the internal default.
```

<a id="sym-1163820"></a>

## FAnalyticsSessionSummaryManager::GetSessionExpirationAge

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 135 · function

```
FTimespan FAnalyticsSessionSummaryManager::GetSessionExpirationAge()
```

Возвращает результат FTimespan::FromDays с аргументами 30. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FTimespan::FromDays(30)
```

<a id="sym-1163821"></a>

## FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 166 · prototype

```
FAnalyticsSessionSummaryManager::FAnalyticsSessionSummaryManager(const FString & ProcessName,const FString & ProcessGroupId,uint32 InCurrentProcessId,uint32 PrincipalProcessId,const FString & UserId,const FString & AppId,const FString & AppVersion,const FString & SessionId,const FString & SessionRootDir)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163648)

Комментарий исходника

```
Delegate constructor.
```

<a id="sym-1163822"></a>

## FAnalyticsSessionSummaryManager::GetSessionFiles

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 169 · prototype

```
TMap<FString,FProcessGroup> FAnalyticsSessionSummaryManager::GetSessionFiles() const
```

Комментарий исходника

```
Returns all processes group (key is process group id) for which files exists.
```

<a id="sym-1163823"></a>

## FAnalyticsSessionSummaryManager::ProcessSummary

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 172 · prototype

```
void FAnalyticsSessionSummaryManager::ProcessSummary(const FString & ProcessGroupId,const FProcessGroup & ProcessGroup)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163659)

Комментарий исходника

```
Processes the information collected by the principal and its subsidiary processes and decides if a summmary can be aggregated and sent.
```

<a id="sym-1163824"></a>

## FAnalyticsSessionSummaryManager::AggregateSummaries

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 175 · prototype

```
bool FAnalyticsSessionSummaryManager::AggregateSummaries(const FString & ProcessGroupId,const FProcessGroup & ProcessGroup,TArray<FAnalyticsEventAttribute> & OutSummaryProperties,TArray<FAnalyticsEventAttribute> & OutInternalProperties)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163664)

Комментарий исходника

```
Loads the summaries created for the application and its subsidiary processes (like Editor/CRC combo) and aggregates summary properties.
```

<a id="sym-1163825"></a>

## FAnalyticsSessionSummaryManager::CleanupFiles

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 178 · prototype

```
bool FAnalyticsSessionSummaryManager::CleanupFiles(const TArray<FPropertyFileInfo> & PropertyFiles,bool bOnSuccess)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163668)

Комментарий исходника

```
Deletes the files used to record and perist the properties.
```

<a id="sym-1163826"></a>

## FAnalyticsSessionSummaryManager::IsOrphanGroupsOwner

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 181 · function

```
bool FAnalyticsSessionSummaryManager::IsOrphanGroupsOwner() const
```

AST · строки 181–181

```
181 Возвращает bOrphanGroupOwner
```

<a id="sym-1163827"></a>

## FAnalyticsSessionSummaryManager::IsPrincipalProcess

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 184 · prototype

```
bool FAnalyticsSessionSummaryManager::IsPrincipalProcess() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163655)

Комментарий исходника

```
Returns whether this manager instance represents the principal process of a group.
```

<a id="sym-1163828"></a>

## FAnalyticsSessionSummaryManager::PruneTrackedPropertyStores

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummaryManager.h, строка 187 · prototype

```
void FAnalyticsSessionSummaryManager::PruneTrackedPropertyStores()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163656)

Комментарий исходника

```
Prune the list of property stores for invalid entries.
```

<a id="sym-1163829"></a>

## FAnalyticsSessionSummarySender::FAnalyticsSessionSummarySender

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummarySender.h, строка 25 · prototype

```
FAnalyticsSessionSummarySender::FAnalyticsSessionSummarySender(IAnalyticsProviderET & Provider,TFunction<bool (const FAnalyticsEventAttribute &)> ShouldEmitFilterFunc=TFunction<bool (const FAnalyticsEventAttribute &)> ())
```

[Разбор связанной реализации](symbols-1164.md#sym-1163672)

Комментарий исходника

```
Construction a summary sender.
@param Provider The analytics provider that will be used to emits the summary event.
@param ShouldEmitFilterFunc A filter function invoked for each properties before sending. If the function is bound and returns false, the property will be filtered out. If unbound, all properties passed to SendSesionSummary() are emitted.
```

<a id="sym-1163830"></a>

## FAnalyticsSessionSummarySender::SendSessionSummary

Source/Runtime/Analytics/AnalyticsET/Public/AnalyticsSessionSummarySender.h, строка 35 · prototype

```
bool FAnalyticsSessionSummarySender::SendSessionSummary(const FString & UserId,const FString & AppId,const FString & AppVersion,const FString & SessionId,const TArray<FAnalyticsEventAttribute> & Properties)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163673)

Комментарий исходника

```
Emits the summary events for the specified session id on behalf of the specified user/app/appversion. The function filters the properties by invoking the functor specified at construction.
@param UserId The user emitting the report.
@param AppId The application for which the reports is emitted.
@param AppVersion The application version for which the report is emitted.
@param SessionId The session is for which the report is emitted.
@param Properties The list of properties that makes up the summary event.
```

<a id="sym-1163831"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPreAnalyticsEventProcessed,TSharedRef<IHttpRequest,ESPMode::ThreadSafe> &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreAnalyticsEventProcessed,TSharedRef<IHttpRequest,ESPMode::ThreadSafe> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1163832"></a>

## IAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 50 · function

```
void IAnalyticsProviderET::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 50–53

```
52 Возвращает RecordEvent(CopyTemp(EventName), Attributes)
```

<a id="sym-1163833"></a>

## IAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 58 · function

```
void IAnalyticsProviderET::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

AST · строки 58–61

```
60 Возвращает RecordEvent(CopyTemp(EventName), Attributes, Mode)
```

<a id="sym-1163834"></a>

## IAnalyticsProviderET::StartSession

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 66 · function

```
bool IAnalyticsProviderET::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 66–71

```
68 Объявляет — FGuid SessionGUID;
69 Вызывает FPlatformMisc::CreateGuid(SessionGUID)
70 Возвращает StartSession(SessionGUID.ToString(EGuidFormats::DigitsWithHyphensInBraces), Attributes)
```

<a id="sym-1163835"></a>

## IAnalyticsProviderET::SetAppID

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 82 · prototype

```
void IAnalyticsProviderET::SetAppID(FString && AppID)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163836"></a>

## IAnalyticsProviderET::GetAppID

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 89 · function

```
const FString & IAnalyticsProviderET::GetAppID() const
```

Границы Ctags · строки 89–89

```
89 Возвращает GetConfig().APIKeyET
```

<a id="sym-1163837"></a>

## IAnalyticsProviderET::SetAppVersion

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 96 · prototype

```
void IAnalyticsProviderET::SetAppVersion(FString && AppVersion)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163838"></a>

## IAnalyticsProviderET::GetAppVersion

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 103 · function

```
const FString & IAnalyticsProviderET::GetAppVersion() const
```

Границы Ctags · строки 103–103

```
103 Возвращает GetConfig().AppVersionET
```

<a id="sym-1163839"></a>

## IAnalyticsProviderET::StartSession

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 108 · prototype

```
bool IAnalyticsProviderET::StartSession(FString InSessionID,const TArray<FAnalyticsEventAttribute> & Attributes)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163840"></a>

## IAnalyticsProviderET::ShouldRecordEvent

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 116 · prototype

```
bool IAnalyticsProviderET::ShouldRecordEvent(const FString & EventName) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163841"></a>

## IAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 121 · prototype

```
void IAnalyticsProviderET::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163842"></a>

## IAnalyticsProviderET::RecordEvent

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 126 · prototype

```
void IAnalyticsProviderET::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163843"></a>

## IAnalyticsProviderET::SetUrlDomain

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 131 · prototype

```
void IAnalyticsProviderET::SetUrlDomain(const FString & Domain,const TArray<FString> & AltDomains)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163844"></a>

## IAnalyticsProviderET::SetUrlPath

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 136 · prototype

```
void IAnalyticsProviderET::SetUrlPath(const FString & Path)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163845"></a>

## IAnalyticsProviderET::SetHeader

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 141 · prototype

```
void IAnalyticsProviderET::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163846"></a>

## IAnalyticsProviderET::SetEventCallback

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 150 · prototype

```
void IAnalyticsProviderET::SetEventCallback(const OnEventRecorded & Callback)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163847"></a>

## IAnalyticsProviderET::BlockUntilFlushed

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 155 · prototype

```
void IAnalyticsProviderET::BlockUntilFlushed(float InTimeoutSec)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163848"></a>

## IAnalyticsProviderET::GetConfig

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 160 · prototype

```
const FAnalyticsET::Config & IAnalyticsProviderET::GetConfig() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163849"></a>

## IAnalyticsProviderET::SetShouldRecordEventFunc

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 166 · prototype

```
void IAnalyticsProviderET::SetShouldRecordEventFunc(const ShouldRecordEventFunction & ShouldRecordEventFunc)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163850"></a>

## IAnalyticsProviderET::OnPreAnalyticsEventProcessed

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 168 · prototype

```
FOnPreAnalyticsEventProcessed & IAnalyticsProviderET::OnPreAnalyticsEventProcessed()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163851"></a>

## IAnalyticsProviderET::OnAnalyticsEventQueued

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsProviderET.h, строка 169 · prototype

```
FOnAnalyticsEventQueued & IAnalyticsProviderET::OnAnalyticsEventQueued()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163852"></a>

## IAnalyticsSessionSummarySender::~IAnalyticsSessionSummarySender

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsSessionSummarySender.h, строка 14 · prototype

```
IAnalyticsSessionSummarySender::~IAnalyticsSessionSummarySender()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1163853"></a>

## IAnalyticsSessionSummarySender::SendSessionSummary

Source/Runtime/Analytics/AnalyticsET/Public/IAnalyticsSessionSummarySender.h, строка 24 · prototype

```
bool IAnalyticsSessionSummarySender::SendSessionSummary(const FString & UserId,const FString & AppId,const FString & AppVersion,const FString & SessionId,const TArray<FAnalyticsEventAttribute> & Properties)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1163854"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/AnalyticsHorde/Private/AnalyticsHorde.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FAnalyticsHorde,AnalyticsHorde)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163855"></a>

## FAnalyticsHorde::StartupModule

Source/Runtime/Analytics/AnalyticsHorde/Private/AnalyticsHorde.cpp, строка 11 · function

```
void FAnalyticsHorde::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1163856"></a>

## FAnalyticsHorde::ShutdownModule

Source/Runtime/Analytics/AnalyticsHorde/Private/AnalyticsHorde.cpp, строка 15 · function

```
void FAnalyticsHorde::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1163857"></a>

## GetServerURL

Source/Runtime/Analytics/AnalyticsHorde/Private/AnalyticsHorde.cpp, строка 19 · function

```
FString GetServerURL()
```

AST · строки 19–31

```
21 Объявляет — static FString ServerURL;
23 Если (ServerURL.IsEmpty())
25   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeServerUrl="), ServerURL))
27     Записывает в ServerURL значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL"))
30 Возвращает ServerURL
```

<a id="sym-1163858"></a>

## GetTelemetryAPI

Source/Runtime/Analytics/AnalyticsHorde/Private/AnalyticsHorde.cpp, строка 33 · function

```
FString GetTelemetryAPI()
```

AST · строки 33–45

```
35 Объявляет — static FString TelemetryAPI;
37 Если (TelemetryAPI.IsEmpty())
39   Если (false == FParse::Value(FCommandLine::Get(), TEXT("HordeTelemetryApi="), TelemetryAPI))
41     Записывает в TelemetryAPI значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_TELEMETRY_API"))
44 Возвращает TelemetryAPI
```

<a id="sym-1163859"></a>

## FAnalyticsHorde::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsHorde/Private/AnalyticsHorde.cpp, строка 47 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsHorde::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 47–77

```
49 Если (GetConfigValue.IsBound())
51   Объявляет — TSharedPtr<IAnalyticsProviderET> AnalyicsProviderET = FAnalyticsET::Get().CreateAnalyticsProviderET(GetConfigValue);
53   Если (AnalyicsProviderET.IsValid())
56     Объявляет — const FString HordeServerURL = GetServerURL();
58     Если (!HordeServerURL.IsEmpty())
60       Объявляет — TArray<FString> AltDomains;
61       Вызывает AnalyicsProviderET->SetUrlDomain(HordeServerURL, AltDomains)
65     Объявляет — const FString HordeTelemetryAPI = GetTelemetryAPI();
67     Если (!HordeTelemetryAPI.IsEmpty())
69       Вызывает AnalyicsProviderET->SetUrlPath(HordeTelemetryAPI)
73   Возвращает AnalyicsProviderET
76 Возвращает nullptr
```

<a id="sym-1163860"></a>

## FAnalyticsHorde::Get

Source/Runtime/Analytics/AnalyticsHorde/Public/AnalyticsHorde.h, строка 26 · function

```
FAnalyticsHorde & FAnalyticsHorde::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsHorde >( "AnalyticsHorde" )
```

<a id="sym-1163861"></a>

## FAnalyticsHorde::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsHorde/Public/AnalyticsHorde.h, строка 45 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsHorde::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163859)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-1163862"></a>

## FAnalyticsHorde::StartupModule

Source/Runtime/Analytics/AnalyticsHorde/Public/AnalyticsHorde.h, строка 48 · prototype

```
void FAnalyticsHorde::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163855)

<a id="sym-1163863"></a>

## FAnalyticsHorde::ShutdownModule

Source/Runtime/Analytics/AnalyticsHorde/Public/AnalyticsHorde.h, строка 49 · prototype

```
void FAnalyticsHorde::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163856)

<a id="sym-1163864"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsLog.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FAnalyticsLog,AnalyticsLog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163865"></a>

## FAnalyticsLog::StartupModule

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsLog.cpp, строка 8 · function

```
void FAnalyticsLog::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1163866"></a>

## FAnalyticsLog::ShutdownModule

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsLog.cpp, строка 12 · function

```
void FAnalyticsLog::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1163867"></a>

## FAnalyticsLog::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsLog.cpp, строка 16 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsLog::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 16–24

```
18 Если (GetConfigValue.IsBound())
20   Возвращает MakeShared<FAnalyticsProviderLog>(GetConfigValue)
23 Возвращает nullptr
```

<a id="sym-1163868"></a>

## FAnalyticsProviderLog::FAnalyticsProviderLog

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 10 · function

```
FAnalyticsProviderLog::FAnalyticsProviderLog(const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

AST · строки 10–45

```
12 Объявляет — FString FileName = GetConfigValue.Execute(TEXT("FileName"), true);
14 Если (FileName.IsEmpty())
17   Записывает в FileName значение TEXT("Telemetry.json")
20 Объявляет — FString FolderPath = GetConfigValue.Execute(TEXT("FolderPath"), true);
22 Если (FolderPath.IsEmpty())
25   Записывает в FolderPath значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE_TELEMETRY_DIR"))
27   Если (FolderPath.IsEmpty())
30     Записывает в FolderPath значение FPaths::ProjectSavedDir() / TEXT("Telemetry")
35 Если (FolderPath.IsEmpty() == false)
37   Если (IFileManager::Get().MakeDirectory(*FolderPath, true))
39     Записывает в WriterPipe значение MakeUnique<UE::Tasks::FPipe>(TEXT("FAnalyticsProviderLog_Writer"))
41     Объявляет — FString FilePath = FolderPath / FileName;
42     Записывает в FileWriter значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FilePath, FILEWRITE_EvenIfReadOnly))
```

<a id="sym-1163869"></a>

## FAnalyticsProviderLog::~FAnalyticsProviderLog

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 47 · function

```
FAnalyticsProviderLog::~FAnalyticsProviderLog()
```

AST · строки 47–55

```
49 Если (WriterPipe.IsValid())
51   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderLog::EndSession::ClosePipe)
52   Вызывает WriterPipe->WaitUntilEmpty()
53   Вызывает WriterPipe.Reset()
```

<a id="sym-1163870"></a>

## FAnalyticsProviderLog::SetSessionID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 57 · function

```
bool FAnalyticsProviderLog::SetSessionID(const FString & InSessionID)
```

AST · строки 57–61

```
59 Записывает в SessionID значение InSessionID
60 Возвращает true
```

<a id="sym-1163871"></a>

## FAnalyticsProviderLog::GetSessionID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 63 · function

```
FString FAnalyticsProviderLog::GetSessionID() const
```

AST · строки 63–66

```
65 Возвращает SessionID
```

<a id="sym-1163872"></a>

## FAnalyticsProviderLog::SetUserID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 68 · function

```
void FAnalyticsProviderLog::SetUserID(const FString & InUserID)
```

Выполняет присваивание UserID из InUserID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–72

```
70 Записывает в UserID значение InUserID
```

<a id="sym-1163873"></a>

## FAnalyticsProviderLog::GetUserID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 74 · function

```
FString FAnalyticsProviderLog::GetUserID() const
```

AST · строки 74–77

```
76 Возвращает UserID
```

<a id="sym-1163874"></a>

## FAnalyticsProviderLog::FlushEvents

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 79 · function

```
void FAnalyticsProviderLog::FlushEvents()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1163875"></a>

## FAnalyticsProviderLog::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 83 · function

```
void FAnalyticsProviderLog::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Выполняет присваивание DefaultEventAttributes из Attributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в DefaultEventAttributes значение Attributes
```

<a id="sym-1163876"></a>

## FAnalyticsProviderLog::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 88 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderLog::GetDefaultEventAttributesSafe() const
```

AST · строки 88–91

```
90 Возвращает DefaultEventAttributes
```

<a id="sym-1163877"></a>

## FAnalyticsProviderLog::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 93 · function

```
int32 FAnalyticsProviderLog::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-1163878"></a>

## FAnalyticsProviderLog::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 98 · function

```
FAnalyticsEventAttribute FAnalyticsProviderLog::GetDefaultEventAttribute(int AttributeIndex) const
```

AST · строки 98–101

```
100 Возвращает AttributeIndex < DefaultEventAttributes.Num() ? DefaultEventAttributes[AttributeIndex] : FAnalyticsEventAttribute()
```

<a id="sym-1163879"></a>

## FAnalyticsProviderLog::StartSession

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 103 · function

```
bool FAnalyticsProviderLog::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 103–110

```
105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderLog::StartSession)
107 Вызывает RecordEvent(TEXT("StartSession"), Attributes)
109 Возвращает true
```

<a id="sym-1163880"></a>

## FAnalyticsProviderLog::EndSession

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 112 · function

```
void FAnalyticsProviderLog::EndSession()
```

AST · строки 112–130

```
114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderLog::EndSession)
116 Вызывает RecordEvent(TEXT("EndSession"))
118 Если (WriterPipe.IsValid())
120   Вызывает WriterPipe->WaitUntilEmpty()
123 Если (FileWriter.IsValid())
125   Вызывает FileWriter->Flush()
126   Вызывает FileWriter->Close()
128   Вызывает FileWriter.Reset()
```

<a id="sym-1163881"></a>

## FAnalyticsProviderLog::RecordEvent

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 132 · function

```
void FAnalyticsProviderLog::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 132–186

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderLog::RecordEvent)
136 Объявляет — static uint32 RecordId(0);
138 Если (FileWriter.IsValid() && WriterPipe.IsValid())
140   Объявляет — TStringBuilder<1024> Builder;
143   Вызывает Builder.Appendf(TEXT("{\"EventName\":\"%s\""), *EventName)
146   Вызывает Builder.Appendf(TEXT(",\"TimestampUTC\":%f"), FDateTime::UtcNow().ToUnixTimestampDecimal())
149   Вызывает Builder.Appendf(TEXT(",\"RecordId\":%d"), RecordId++)
152   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes(Attributes);
154   Если (DefaultEventAttributes.Num())
157     Вызывает EventAttributes.Append(DefaultEventAttributes)
161   Перебор — for (const FAnalyticsEventAttribute& Attribute : EventAttributes)
164     Если (Attribute.IsJsonFragment())
166       Вызывает Builder.Appendf(TEXT(",\"%s\":%s"), *Attribute.GetName(), *Attribute.GetValue())
168     Иначе
170       Вызывает Builder.Appendf(TEXT(",\"%s\":\"%s\""), *Attribute.GetName(), *Attribute.GetValue())
174   Вызывает Builder.Append(TEXT("}"))
176   Объявляет — FString FinalOutput = Builder.ToString();
178   Вызывает WriterPipe->Launch(TEXT("FAnalyticsProviderLog_WriteJob"), [this, FinalOutput = MoveTemp(FinalOutput)]() { TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderLog_WriteJob); FileWriter->Logf(TEXT("%s"), *FinalOutput); FileWriter->Flush(); })
```

<a id="sym-1163882"></a>

## FAnalyticsProviderLog::RecordEvent::__anonc17189980102

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.cpp, строка 179 · function

```
FAnalyticsProviderLog::RecordEvent::__anonc17189980102()
```

Лямбда AST · строки 179–184

```
178 Захват лямбды — [this, FinalOutput = MoveTemp(FinalOutput)]
180 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderLog_WriteJob)
182 Вызывает FileWriter->Logf(TEXT("%s"), *FinalOutput)
183 Вызывает FileWriter->Flush()
```

<a id="sym-1163883"></a>

## FAnalyticsProviderLog::FAnalyticsProviderLog

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 20 · prototype

```
FAnalyticsProviderLog::FAnalyticsProviderLog(const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163868)

<a id="sym-1163884"></a>

## FAnalyticsProviderLog::~FAnalyticsProviderLog

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 21 · prototype

```
FAnalyticsProviderLog::~FAnalyticsProviderLog()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163869)

<a id="sym-1163885"></a>

## FAnalyticsProviderLog::StartSession

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 23 · prototype

```
bool FAnalyticsProviderLog::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163879)

<a id="sym-1163886"></a>

## FAnalyticsProviderLog::EndSession

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 24 · prototype

```
void FAnalyticsProviderLog::EndSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163880)

<a id="sym-1163887"></a>

## FAnalyticsProviderLog::FlushEvents

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 26 · prototype

```
void FAnalyticsProviderLog::FlushEvents()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163874)

<a id="sym-1163888"></a>

## FAnalyticsProviderLog::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 28 · prototype

```
void FAnalyticsProviderLog::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163875)

<a id="sym-1163889"></a>

## FAnalyticsProviderLog::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 29 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderLog::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163876)

<a id="sym-1163890"></a>

## FAnalyticsProviderLog::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 30 · prototype

```
int32 FAnalyticsProviderLog::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163877)

<a id="sym-1163891"></a>

## FAnalyticsProviderLog::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 31 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderLog::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163878)

<a id="sym-1163892"></a>

## FAnalyticsProviderLog::SetSessionID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 32 · prototype

```
bool FAnalyticsProviderLog::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163870)

<a id="sym-1163893"></a>

## FAnalyticsProviderLog::SetUserID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 33 · prototype

```
void FAnalyticsProviderLog::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163872)

<a id="sym-1163894"></a>

## FAnalyticsProviderLog::GetSessionID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 35 · prototype

```
FString FAnalyticsProviderLog::GetSessionID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163871)

<a id="sym-1163895"></a>

## FAnalyticsProviderLog::GetUserID

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 36 · prototype

```
FString FAnalyticsProviderLog::GetUserID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163873)

<a id="sym-1163896"></a>

## FAnalyticsProviderLog::RecordEvent

Source/Runtime/Analytics/AnalyticsLog/Private/AnalyticsProviderLog.h, строка 38 · prototype

```
void FAnalyticsProviderLog::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1164.md#sym-1163881)

<a id="sym-1163897"></a>

## FAnalyticsLog::Get

Source/Runtime/Analytics/AnalyticsLog/Public/AnalyticsLog.h, строка 32 · function

```
FAnalyticsLog & FAnalyticsLog::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsLog >( "AnalyticsLog" )
```

<a id="sym-1163898"></a>

## FAnalyticsLog::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsLog/Public/AnalyticsLog.h, строка 40 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsLog::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163867)

Комментарий исходника

```
IAnalyticsProviderModule interface.
```

<a id="sym-1163899"></a>

## FAnalyticsLog::StartupModule

Source/Runtime/Analytics/AnalyticsLog/Public/AnalyticsLog.h, строка 43 · prototype

```
void FAnalyticsLog::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163865)

<a id="sym-1163900"></a>

## FAnalyticsLog::ShutdownModule

Source/Runtime/Analytics/AnalyticsLog/Public/AnalyticsLog.h, строка 44 · prototype

```
void FAnalyticsLog::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163866)

<a id="sym-1163901"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FAnalyticsSwrve,AnalyticsSwrve)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163902"></a>

## FAnalyticsProviderSwrve::FAnalyticsProviderSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 25 · prototype

```
FAnalyticsProviderSwrve::FAnalyticsProviderSwrve(const FAnalyticsSwrve::Config & ConfigValues)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163930)

<a id="sym-1163903"></a>

## FAnalyticsProviderSwrve::StartSession

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 27 · prototype

```
bool FAnalyticsProviderSwrve::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163933)

<a id="sym-1163904"></a>

## FAnalyticsProviderSwrve::EndSession

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 28 · prototype

```
void FAnalyticsProviderSwrve::EndSession()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163934)

<a id="sym-1163905"></a>

## FAnalyticsProviderSwrve::FlushEvents

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 30 · function

```
void FAnalyticsProviderSwrve::FlushEvents()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1163906"></a>

## FAnalyticsProviderSwrve::SetUserID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 32 · prototype

```
void FAnalyticsProviderSwrve::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163935)

<a id="sym-1163907"></a>

## FAnalyticsProviderSwrve::GetUserID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 33 · prototype

```
FString FAnalyticsProviderSwrve::GetUserID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163936)

<a id="sym-1163908"></a>

## FAnalyticsProviderSwrve::GetSessionID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 35 · prototype

```
FString FAnalyticsProviderSwrve::GetSessionID() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163937)

<a id="sym-1163909"></a>

## FAnalyticsProviderSwrve::SetSessionID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 36 · prototype

```
bool FAnalyticsProviderSwrve::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163938)

<a id="sym-1163910"></a>

## FAnalyticsProviderSwrve::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 38 · prototype

```
void FAnalyticsProviderSwrve::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163945)

<a id="sym-1163911"></a>

## FAnalyticsProviderSwrve::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 39 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderSwrve::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163946)

<a id="sym-1163912"></a>

## FAnalyticsProviderSwrve::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 40 · prototype

```
int32 FAnalyticsProviderSwrve::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163947)

<a id="sym-1163913"></a>

## FAnalyticsProviderSwrve::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 41 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderSwrve::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163948)

<a id="sym-1163914"></a>

## FAnalyticsProviderSwrve::RecordEvent

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 43 · prototype

```
void FAnalyticsProviderSwrve::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163939)

<a id="sym-1163915"></a>

## FAnalyticsProviderSwrve::RecordItemPurchase

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 44 · prototype

```
void FAnalyticsProviderSwrve::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163940)

<a id="sym-1163916"></a>

## FAnalyticsProviderSwrve::RecordCurrencyPurchase

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 45 · prototype

```
void FAnalyticsProviderSwrve::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163941)

<a id="sym-1163917"></a>

## FAnalyticsProviderSwrve::RecordCurrencyGiven

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 46 · prototype

```
void FAnalyticsProviderSwrve::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163942)

<a id="sym-1163918"></a>

## FAnalyticsProviderSwrve::~FAnalyticsProviderSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 48 · prototype

```
FAnalyticsProviderSwrve::~FAnalyticsProviderSwrve()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163931)

<a id="sym-1163919"></a>

## FAnalyticsProviderSwrve::GetAPIKey

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 50 · function

```
FString FAnalyticsProviderSwrve::GetAPIKey() const
```

AST · строки 50–50

```
50 Возвращает APIKey
```

<a id="sym-1163920"></a>

## FAnalyticsProviderSwrve::SendToSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 53 · prototype

```
bool FAnalyticsProviderSwrve::SendToSwrve(const FString & MethodName,const FString & OptionalParams,const FString & Payload)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163932)

Комментарий исходника

```
Sends a request to SWRVE (helper func).
```

<a id="sym-1163921"></a>

## FAnalyticsProviderSwrve::SendToSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 56 · function

```
bool FAnalyticsProviderSwrve::SendToSwrve(const FString & MethodName,const FString & OptionalParams)
```

AST · строки 56–59

```
58 Возвращает SendToSwrve(MethodName, OptionalParams, FString())
```

<a id="sym-1163922"></a>

## FAnalyticsProviderSwrve::SendToSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 61 · function

```
bool FAnalyticsProviderSwrve::SendToSwrve(const FString & MethodName)
```

AST · строки 61–64

```
63 Возвращает SendToSwrve(MethodName, FString(), FString())
```

<a id="sym-1163923"></a>

## FAnalyticsProviderSwrve::EventRequestComplete

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 88 · prototype

```
void FAnalyticsProviderSwrve::EventRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163943)

Комментарий исходника

```
Delegate called when an event Http request completes
```

<a id="sym-1163924"></a>

## FAnalyticsProviderSwrve::ABTestRequestComplete

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 93 · prototype

```
void FAnalyticsProviderSwrve::ABTestRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163944)

Комментарий исходника

```
Delegate called when an AB test Http request completes
```

<a id="sym-1163925"></a>

## FAnalyticsSwrve::StartupModule

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 101 · function

```
void FAnalyticsSwrve::StartupModule()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1163926"></a>

## FAnalyticsSwrve::ShutdownModule

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 105 · function

```
void FAnalyticsSwrve::ShutdownModule()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1163927"></a>

## FAnalyticsSwrve::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 109 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsSwrve::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 109–124

```
111 Если (GetConfigValue.IsBound())
113   Объявляет — Config ConfigValues;
114   Записывает в ConfigValues.APIKeySwrve значение GetConfigValue.Execute(Config::GetKeyNameForAPIKey(), true)
115   Записывает в ConfigValues.APIServerSwrve значение GetConfigValue.Execute(Config::GetKeyNameForAPIServer(), false)
116   Записывает в ConfigValues.AppVersionSwrve значение GetConfigValue.Execute(Config::GetKeyNameForAppVersion(), false)
117   Возвращает CreateAnalyticsProvider(ConfigValues)
119 Иначе
121   Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider called with an unbound delegate")
123 Возвращает NULL
```

<a id="sym-1163928"></a>

## FAnalyticsSwrve::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 126 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsSwrve::CreateAnalyticsProvider(const Config & ConfigValues) const
```

AST · строки 126–135

```
129 Если (ConfigValues.APIKeySwrve.IsEmpty())
131   Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider config did not contain required parameter %ls", *Config::GetKeyNameForAPIKey())
132   Возвращает NULL
134 Возвращает TSharedPtr<IAnalyticsProvider>(new FAnalyticsProviderSwrve(ConfigValues))
```

<a id="sym-1163929"></a>

## ApplyABTestDiffs

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 140 · function

```
void ApplyABTestDiffs(const FString & ResourceDiffPayload)
```

AST · строки 140–186

```
143 Объявляет — FString ResourceDiffPayloadJson = FString("{\"Tests\":") + ResourceDiffPayload + TEXT("}");
145 Объявляет — TSharedPtr<FJsonObject> JsonObject;
146 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create( ResourceDiffPayloadJson );
148 Если ( FJsonSerializer::Deserialize( Reader, JsonObject ) )
150   Объявляет — TArray<TSharedPtr<FJsonValue> > Tests = JsonObject->GetArrayField(TEXT("Tests"));
151   Цикл — for (TArray<TSharedPtr<FJsonValue> >::TConstIterator it(Tests); it; ++it)
153     Объявляет — TSharedPtr<FJsonObject> TestObj = (*it)->AsObject();
154     Объявляет — FString IniKey = TestObj->GetStringField(TEXT("uid"));
155     Объявляет — TArray<FString> IniTokens;
156     Вызывает IniKey.ParseIntoArray(IniTokens, TEXT("."), false)
157     Если (IniTokens.Num() < 2)
159       Вызывает UE_LOGF(LogAnalytics, Warning, "Failed to parse resource name %ls into an INI file and section", *IniKey)
160       Переходит к следующей итерации — continue;
162     Объявляет — TSharedPtr<FJsonObject> TestDiff = TestObj->GetObjectField(TEXT("diff"));
163     Цикл — for (TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::TConstIterator ResIt(TestDiff->Values); ResIt; ++ResIt)
165       Объявляет — FString NewValue = TestDiff->GetObjectField(ResIt.Key())->GetStringField(TEXT("new"));
166       Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "Got an ABTtest resource for Engine[%ls]%ls=%ls", *IniTokens[1], *ResIt.Key(), *NewValue)
167       Если (IniTokens[0] == TEXT("Engine"))
169         Вызывает GConfig->SetString(*IniTokens[1], *ResIt.Key(), *NewValue, GEngineIni)
171       Иначе
171         Если (IniTokens[0] == TEXT("Game"))
173           Вызывает GConfig->SetString(*IniTokens[1], *ResIt.Key(), *NewValue, GGameIni)
175         Иначе
177           Вызывает UE_LOGF(LogAnalytics, Warning, "Didn't understand INI resource name %ls for ABTest resource", *IniTokens[0])
182 Иначе
184   Вызывает UE_LOGF(LogAnalytics, Warning, "Failed to parse Swrve AB test resource diff payload '%ls'. Errors: %ls", *ResourceDiffPayload, *Reader->GetErrorMessage())
```

<a id="sym-1163930"></a>

## FAnalyticsProviderSwrve::FAnalyticsProviderSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 191 · function

```
FAnalyticsProviderSwrve::FAnalyticsProviderSwrve(const FAnalyticsSwrve::Config & ConfigValues)
```

AST · строки 191–225

```
192 Инициализирует — :bSessionInProgress(false) ,NextEventRateDetectionWindowTimeSec(FPlatformTime::Seconds() + kEventRateDetectionWindowTimeSec) ,EventRateDetectionWindowCount(0)
196 Вызывает UE_LOGF(LogAnalytics, Verbose, "Initializing Swrve Analytics provider")
198 Записывает в APIKey значение ConfigValues.APIKeySwrve
199 Если (APIKey.IsEmpty())
201   Вызывает UE_LOGF(LogAnalytics, Warning, "AnalyticsSwrve missing APIKey. No events will be processed.")
204 Записывает в APIServer значение ConfigValues.APIServerSwrve.IsEmpty() ? GetAnalyticsBuildType() == EAnalyticsBuildType::Debug ? FAnalyticsSwrve::Config::GetDefaultAPIServerDebug() : FAnalyticsSwrve::Config::GetDefaultAPIServer() : ConfigValues.APIServerSwrve
211 Записывает в AppVersion значение ConfigValues.AppVersionSwrve.IsEmpty() ? FString::Printf(TEXT("%d"), FEngineVersion::Current().GetChangelist()) : FString::Printf(TEXT("%s.%d"), *ConfigValues.AppVersionSwrve, FEngineVersion::Current().GetChangelist())
215 Вызывает UE_LOGF(LogAnalytics, Log, "Swrve APIKey = %ls. APIServer = %ls. AppVersion = %ls", *APIKey, *APIServer, *AppVersion)
218 Ветка препроцессора — #if !UE_BUILD_SHIPPING
219   Объявляет — FString ConfigUserID;
220   Если (FParse::Value(FCommandLine::Get(), TEXT("ANALYTICSUSERID="), ConfigUserID, false))
222     Вызывает SetUserID(ConfigUserID)
```

<a id="sym-1163931"></a>

## FAnalyticsProviderSwrve::~FAnalyticsProviderSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 227 · function

```
FAnalyticsProviderSwrve::~FAnalyticsProviderSwrve()
```

AST · строки 227–231

```
229 Вызывает UE_LOGF(LogAnalytics, Verbose, "Destroying Swrve Analytics provider")
230 Вызывает EndSession()
```

<a id="sym-1163932"></a>

## FAnalyticsProviderSwrve::SendToSwrve

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 234 · function

```
bool FAnalyticsProviderSwrve::SendToSwrve(const FString & MethodName,const FString & OptionalParams,const FString & Payload)
```

AST · строки 234–280

```
236 Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "Swrve Method: %ls. Params: %ls. Payload:\n%ls", *MethodName, *OptionalParams, *Payload)
238 Если (UserID.IsEmpty())
240   Вызывает UE_LOGF(LogAnalytics, Warning, "%ls called without a valid UserID. Ignoring.", *MethodName)
241   Возвращает false
245 Вызывает UE_SUPPRESS(LogAnalytics, Warning, { // increment the call count in this time window EventRateDetectionWindowCount++; double Now = FPlatformTime::Seconds(); // if we're at or past time to check the rate (once per minute, usually) if (Now >= NextEventRateDetectionWindowTimeSec) { // Could be WAAAYYY past the time window, so compute accurate time passage since this window started. double TimePassedSec = Now - (NextEventRateDetectionWindowTimeSec - kEventRateDetectionWindowTimeSec); double ActualRate = EventRateDetectionWindowCount / TimePassedSec; double LimitRate = kEventRateDetectionCountThreshold / kEventRateDetectionWindowTimeSec; // if the actual rate exceeds the limit rate, then warn the user. if (ActualRate >= LimitRate) { UE_LOGF(LogAnalytics, Warning, "Sending too many events to Swrve (%d) in the past %.2lf seconds (Rate of %.2lf / sec, Max Rate is %.2lf / sec). You may be exceeding Swrve quotas.", EventRateDetectionWindowCount, TimePassedSec, ActualRate, LimitRate); } // reset teh time window. EventRateDetectionWindowCount = 0; NextEventRateDetectionWindowTimeSec = Now + kEventRateDetectionWindowTimeSec; } })
269 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
270 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), Payload.IsEmpty() ? TEXT("text/plain") : TEXT("application/x-www-form-urlencoded; charset=utf-8"))
272 Вызывает HttpRequest->SetURL(FString::Printf(TEXT("%s%s?api_key=%s&user=%s&app_version=%s%s%s"), *APIServer, *MethodName, *APIKey, *UserID, *AppVersion, OptionalParams.IsEmpty() ? TEXT("") : TEXT("&"), *OptionalParams))
274 Вызывает HttpRequest->SetVerb(Payload.IsEmpty() ? TEXT("GET") : TEXT("POST"))
275 Вызывает HttpRequest->SetContentAsString(Payload)
276 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FAnalyticsProviderSwrve::EventRequestComplete)
277 Вызывает HttpRequest->ProcessRequest()
279 Возвращает true
```

<a id="sym-1163933"></a>

## FAnalyticsProviderSwrve::StartSession

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 286 · function

```
bool FAnalyticsProviderSwrve::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 286–308

```
288 Вызывает UE_LOGF(LogAnalytics, Log, "AnalyticsSwrve::StartSession [%ls]",*APIKey)
290 Записывает в bSessionInProgress значение SendToSwrve(TEXT("1/session_start"))
292 Если (bSessionInProgress)
295   Вызывает RecordEvent(TEXT("SessionAttributes"), Attributes)
298   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
299   Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("text/plain"))
300   Вызывает HttpRequest->SetURL(FString::Printf(TEXT("https://abtest.swrve.com/api/1/user_resources_diff?api_key=%s&user=%s&app_version=%s"), *APIKey, *UserID, *AppVersion))
302   Вызывает HttpRequest->SetVerb(TEXT("GET"))
303   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FAnalyticsProviderSwrve::ABTestRequestComplete)
304   Вызывает HttpRequest->ProcessRequest()
307 Возвращает bSessionInProgress
```

<a id="sym-1163934"></a>

## FAnalyticsProviderSwrve::EndSession

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 313 · function

```
void FAnalyticsProviderSwrve::EndSession()
```

AST · строки 313–320

```
315 Если (bSessionInProgress)
317   Вызывает SendToSwrve(TEXT("1/session_end"))
319 Записывает в bSessionInProgress значение false
```

<a id="sym-1163935"></a>

## FAnalyticsProviderSwrve::SetUserID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 322 · function

```
void FAnalyticsProviderSwrve::SetUserID(const FString & InUserID)
```

AST · строки 322–334

```
325 Если (!FParse::Value(FCommandLine::Get(), TEXT("ANALYTICSUSERID="), UserID, false))
327   Вызывает UE_LOGF(LogAnalytics, Log, "SetUserId %ls", *InUserID)
328   Записывает в UserID значение InUserID
330 Иначе
330   Если (UserID != InUserID)
332     Вызывает UE_LOGF(LogAnalytics, Log, "Overriding SetUserId %ls with cmdline UserId of %ls.", *InUserID, *UserID)
```

<a id="sym-1163936"></a>

## FAnalyticsProviderSwrve::GetUserID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 336 · function

```
FString FAnalyticsProviderSwrve::GetUserID() const
```

AST · строки 336–339

```
338 Возвращает UserID
```

<a id="sym-1163937"></a>

## FAnalyticsProviderSwrve::GetSessionID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 341 · function

```
FString FAnalyticsProviderSwrve::GetSessionID() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–345

```
344 Возвращает FString()
```

<a id="sym-1163938"></a>

## FAnalyticsProviderSwrve::SetSessionID

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 347 · function

```
bool FAnalyticsProviderSwrve::SetSessionID(const FString & InSessionID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 347–351

```
350 Возвращает false
```

<a id="sym-1163939"></a>

## FAnalyticsProviderSwrve::RecordEvent

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 354 · function

```
void FAnalyticsProviderSwrve::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 354–385

```
357 Объявляет — FString EventParams = "swrve_payload=";
359 Если (Attributes.Num() > 0)
361   Обновляет EventParams операцией += с TEXT("{")
364   Цикл — for (int Ndx = 0; Ndx < DefaultEventAttributes.Num(); ++Ndx)
366     Если (Ndx > 0)
368       Обновляет EventParams операцией += с TEXT(",")
370     Обновляет EventParams операцией += с FString("\"") + DefaultEventAttributes[Ndx].GetName() + TEXT("\": \"") + DefaultEventAttributes[Ndx].GetValue() + TEXT("\"")
374   Цикл — for (int Ndx=0;Ndx<Attributes.Num();++Ndx)
376     Если (Ndx > 0)
378       Обновляет EventParams операцией += с TEXT(",")
380     Обновляет EventParams операцией += с FString("\"") + Attributes[Ndx].GetName() + TEXT("\": \"") + Attributes[Ndx].GetValue()+ TEXT("\"")
382   Обновляет EventParams операцией += с TEXT("}")
384 Вызывает SendToSwrve(TEXT("1/event"), FString::Printf(TEXT("name=%s"), *EventName), EventParams)
```

<a id="sym-1163940"></a>

## FAnalyticsProviderSwrve::RecordItemPurchase

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 387 · function

```
void FAnalyticsProviderSwrve::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

AST · строки 387–391

```
389 Вызывает SendToSwrve(TEXT("1/purchase"), FString::Printf(TEXT("item=%s&cost=%d&quantity=%d&currency=%s"), *ItemId, PerItemCost, ItemQuantity, *Currency))
```

<a id="sym-1163941"></a>

## FAnalyticsProviderSwrve::RecordCurrencyPurchase

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 393 · function

```
void FAnalyticsProviderSwrve::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST · строки 393–397

```
395 Вызывает SendToSwrve(TEXT("1/buy_in"), FString::Printf(TEXT("cost=%.2f&local_currency=%s&payment_provider=%s&reward_amount=%d&reward_currency=%s"), RealMoneyCost, *RealCurrencyType, *PaymentProvider, GameCurrencyAmount, *GameCurrencyType))
```

<a id="sym-1163942"></a>

## FAnalyticsProviderSwrve::RecordCurrencyGiven

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 399 · function

```
void FAnalyticsProviderSwrve::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST · строки 399–403

```
401 Вызывает SendToSwrve(TEXT("1/currency_given"), FString::Printf(TEXT("given_currency=%s&given_amount=%d"), *GameCurrencyType, GameCurrencyAmount))
```

<a id="sym-1163943"></a>

## FAnalyticsProviderSwrve::EventRequestComplete

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 405 · function

```
void FAnalyticsProviderSwrve::EventRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 405–419

```
408 Если (bSucceeded && HttpResponse.IsValid())
411   Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "Swrve response for [%ls]. Code: %d. Payload: %ls", *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *HttpResponse->GetContentAsString())
414 Иначе
416   Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "Swrve response for [%ls]. No response", *HttpRequest->GetURL())
```

<a id="sym-1163944"></a>

## FAnalyticsProviderSwrve::ABTestRequestComplete

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 421 · function

```
void FAnalyticsProviderSwrve::ABTestRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 421–445

```
424 Если (bSucceeded && HttpResponse.IsValid())
427   Вызывает UE_LOGF(LogAnalytics, VeryVerbose, "Swrve ABTest response for [%ls]. Code: %d. Payload: %ls", *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *HttpResponse->GetContentAsString())
430   Если (HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok)
432     Вызывает ApplyABTestDiffs(HttpResponse->GetContentAsString())
434   Иначе
436     Вызывает UE_LOGF(LogAnalytics, Warning, "Swrve returned failure for AB test resources request [%ls]. Code: %d. Payload: %ls", *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *HttpResponse->GetContentAsString())
440 Иначе
442   Вызывает UE_LOGF(LogAnalytics, Warning, "Swrve ABTest response for [%ls]. No response", *HttpRequest->GetURL())
```

<a id="sym-1163945"></a>

## FAnalyticsProviderSwrve::SetDefaultEventAttributes

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 447 · function

```
void FAnalyticsProviderSwrve::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Выполняет присваивание DefaultEventAttributes из Attributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 447–450

```
449 Записывает в DefaultEventAttributes значение Attributes
```

<a id="sym-1163946"></a>

## FAnalyticsProviderSwrve::GetDefaultEventAttributesSafe

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 452 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderSwrve::GetDefaultEventAttributesSafe() const
```

AST · строки 452–455

```
454 Возвращает DefaultEventAttributes
```

<a id="sym-1163947"></a>

## FAnalyticsProviderSwrve::GetDefaultEventAttributeCount

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 457 · function

```
int32 FAnalyticsProviderSwrve::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-1163948"></a>

## FAnalyticsProviderSwrve::GetDefaultEventAttribute

Source/Runtime/Analytics/AnalyticsSwrve/Private/AnalyticsSwrve.cpp, строка 462 · function

```
FAnalyticsEventAttribute FAnalyticsProviderSwrve::GetDefaultEventAttribute(int AttributeIndex) const
```

Возвращает результат индексирования DefaultEventAttributes значением AttributeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DefaultEventAttributes.

AST · строки 462–465

```
464 Возвращает DefaultEventAttributes[AttributeIndex]
```

<a id="sym-1163949"></a>

## FAnalyticsSwrve::Get

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 30 · function

```
FAnalyticsSwrve & FAnalyticsSwrve::Get()
```

Границы Ctags · строки 30–33

```
32 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsSwrve >( "AnalyticsSwrve" )
```

<a id="sym-1163950"></a>

## FAnalyticsSwrve::Config::GetKeyNameForAPIKey

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 50 · function

```
FString FAnalyticsSwrve::Config::GetKeyNameForAPIKey()
```

Возвращает результат TEXT с аргументами "APIKeySwrve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("APIKeySwrve")
```

<a id="sym-1163951"></a>

## FAnalyticsSwrve::Config::GetKeyNameForAPIServer

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 52 · function

```
FString FAnalyticsSwrve::Config::GetKeyNameForAPIServer()
```

Возвращает результат TEXT с аргументами "APIServerSwrve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TEXT("APIServerSwrve")
```

<a id="sym-1163952"></a>

## FAnalyticsSwrve::Config::GetKeyNameForAppVersion

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 54 · function

```
FString FAnalyticsSwrve::Config::GetKeyNameForAppVersion()
```

Возвращает результат TEXT с аргументами "AppVersionSwrve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает TEXT("AppVersionSwrve")
```

<a id="sym-1163953"></a>

## FAnalyticsSwrve::Config::GetDefaultAPIServer

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 56 · function

```
FString FAnalyticsSwrve::Config::GetDefaultAPIServer()
```

Возвращает результат TEXT с аргументами "https://api.swrve.com/". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает TEXT("https://api.swrve.com/")
```

<a id="sym-1163954"></a>

## FAnalyticsSwrve::Config::GetDefaultAPIServerDebug

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 58 · function

```
FString FAnalyticsSwrve::Config::GetDefaultAPIServerDebug()
```

Возвращает результат TEXT с аргументами "https://debug.api.swrve.com/". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает TEXT("https://debug.api.swrve.com/")
```

<a id="sym-1163955"></a>

## FAnalyticsSwrve::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 70 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsSwrve::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163927)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-1163956"></a>

## FAnalyticsSwrve::CreateAnalyticsProvider

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 75 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsSwrve::CreateAnalyticsProvider(const Config & ConfigValues) const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163928)

Комментарий исходника

```
Construct an analytics provider directly from a config object.
```

<a id="sym-1163957"></a>

## FAnalyticsSwrve::StartupModule

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 78 · prototype

```
void FAnalyticsSwrve::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163925)

<a id="sym-1163958"></a>

## FAnalyticsSwrve::ShutdownModule

Source/Runtime/Analytics/AnalyticsSwrve/Public/AnalyticsSwrve.h, строка 79 · prototype

```
void FAnalyticsSwrve::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163926)

<a id="sym-1163959"></a>

## UAnalyticsSettingsBase::GetReleaseIniSection

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 27 · function

```
FString UAnalyticsSettingsBase::GetReleaseIniSection() const
```

Возвращает результат TEXT с аргументами "Analytics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("Analytics")
```

<a id="sym-1163960"></a>

## UAnalyticsSettingsBase::GetDebugIniSection

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 28 · function

```
FString UAnalyticsSettingsBase::GetDebugIniSection() const
```

Возвращает результат TEXT с аргументами "AnalyticsDebug". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("AnalyticsDebug")
```

<a id="sym-1163961"></a>

## UAnalyticsSettingsBase::GetTestIniSection

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 29 · function

```
FString UAnalyticsSettingsBase::GetTestIniSection() const
```

Возвращает результат TEXT с аргументами "AnalyticsTest". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("AnalyticsTest")
```

<a id="sym-1163962"></a>

## UAnalyticsSettingsBase::GetDevelopmentIniSection

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 30 · function

```
FString UAnalyticsSettingsBase::GetDevelopmentIniSection() const
```

Возвращает результат TEXT с аргументами "AnalyticsDevelopment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("AnalyticsDevelopment")
```

<a id="sym-1163963"></a>

## UAnalyticsSettingsBase::GetIniName

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 31 · function

```
FString UAnalyticsSettingsBase::GetIniName() const
```

AST · строки 31–31

```
31 Возвращает FString::Printf(TEXT("%sDefaultEngine.ini"), *FPaths::SourceConfigDir())
```

<a id="sym-1163964"></a>

## UAnalyticsSettingsBase::PostInitProperties

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 39 · function

```
void UAnalyticsSettingsBase::PostInitProperties()
```

AST · строки 39–44

```
41 Вызывает Super::PostInitProperties()
43 Вызывает ReadConfigSettings()
```

<a id="sym-1163965"></a>

## UAnalyticsSettingsBase::PostEditChangeProperty

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 46 · function

```
void UAnalyticsSettingsBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–53

```
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
50 Вызывает WriteConfigSettings()
52 Вызывает GConfig->Flush(false, GetIniName())
```

<a id="sym-1163966"></a>

## UAnalyticsSettingsBase::GetCategoryName

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 58 · prototype

```
FName UAnalyticsSettingsBase::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1164.md#sym-1163976)

Комментарий исходника

```
Gets the category for the settings, some high level grouping like, Editor, Engine, Game...etc.
```

<a id="sym-1163967"></a>

## UAnalyticsSettingsBase::ReadConfigSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 65 · function

```
void UAnalyticsSettingsBase::ReadConfigSettings()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1163968"></a>

## UAnalyticsSettingsBase::WriteConfigSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 69 · function

```
void UAnalyticsSettingsBase::WriteConfigSettings()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1163969"></a>

## UAnalyticsSettingsBase::GetSectionText

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 73 · function

```
FText UAnalyticsSettingsBase::GetSectionText() const
```

AST · строки 73–76

```
75 Возвращает SettingsDisplayName
```

<a id="sym-1163970"></a>

## UAnalyticsSettingsBase::GetSectionDescription

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 78 · function

```
FText UAnalyticsSettingsBase::GetSectionDescription() const
```

AST · строки 78–81

```
80 Возвращает SettingsTooltip
```

<a id="sym-1163971"></a>

## UAnalyticsSettings::ReadConfigSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 112 · prototype

```
void UAnalyticsSettings::ReadConfigSettings()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163977)

Комментарий исходника

```
Provides a mechanism to read the section based information into this UObject's properties
```

<a id="sym-1163972"></a>

## UAnalyticsSettings::WriteConfigSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Classes/AnalyticsSettings.h, строка 116 · prototype

```
void UAnalyticsSettings::WriteConfigSettings()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163978)

Комментарий исходника

```
Provides a mechanism to save this object's properties to the section based ini values
```

<a id="sym-1163973"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/AnalyticsVisualEditing/Private/AnalyticsVisualEditing.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FAnalyticsVisualEditingModule,AnalyticsVisualEditing)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163974"></a>

## UAnalyticsSettingsBase::UAnalyticsSettingsBase

Source/Runtime/Analytics/AnalyticsVisualEditing/Private/AnalyticsVisualEditing.cpp, строка 14 · function

```
UAnalyticsSettingsBase::UAnalyticsSettingsBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1163975"></a>

## UAnalyticsSettings::UAnalyticsSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Private/AnalyticsVisualEditing.cpp, строка 19 · function

```
UAnalyticsSettings::UAnalyticsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–24

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в SettingsDisplayName значение LOCTEXT("SettingsDisplayName", "Providers")
23 Записывает в SettingsTooltip значение LOCTEXT("SettingsTooltip", "Configures which analytics provider to use per build type")
```

<a id="sym-1163976"></a>

## UAnalyticsSettingsBase::GetCategoryName

Source/Runtime/Analytics/AnalyticsVisualEditing/Private/AnalyticsVisualEditing.cpp, строка 26 · function

```
FName UAnalyticsSettingsBase::GetCategoryName() const
```

AST · строки 26–29

```
28 Возвращает AnalyticsName
```

<a id="sym-1163977"></a>

## UAnalyticsSettings::ReadConfigSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Private/AnalyticsVisualEditing.cpp, строка 31 · function

```
void UAnalyticsSettings::ReadConfigSettings()
```

AST · строки 31–49

```
33 Записывает в ReleaseProviderName значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("ProviderModuleName"), true)
34 Записывает в DevelopmentProviderName значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetDevelopmentIniSection(), TEXT("ProviderModuleName"), true)
35 Если (DevelopmentProviderName.Len() == 0)
37   Записывает в DevelopmentProviderName значение ReleaseProviderName
39 Записывает в TestProviderName значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetTestIniSection(), TEXT("ProviderModuleName"), true)
40 Если (TestProviderName.Len() == 0)
42   Записывает в TestProviderName значение ReleaseProviderName
44 Записывает в DebugProviderName значение FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetDebugIniSection(), TEXT("ProviderModuleName"), true)
45 Если (DebugProviderName.Len() == 0)
47   Записывает в DebugProviderName значение ReleaseProviderName
```

<a id="sym-1163978"></a>

## UAnalyticsSettings::WriteConfigSettings

Source/Runtime/Analytics/AnalyticsVisualEditing/Private/AnalyticsVisualEditing.cpp, строка 51 · function

```
void UAnalyticsSettings::WriteConfigSettings()
```

AST · строки 51–57

```
53 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetReleaseIniSection(), TEXT("ProviderModuleName"), ReleaseProviderName)
54 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetDevelopmentIniSection(), TEXT("ProviderModuleName"), DevelopmentProviderName)
55 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetTestIniSection(), TEXT("ProviderModuleName"), TestProviderName)
56 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetDebugIniSection(), TEXT("ProviderModuleName"), DebugProviderName)
```

<a id="sym-1163979"></a>

## FTelemetryRouter::CheckNotReentrant

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 11 · function

```
void FTelemetryRouter::CheckNotReentrant()
```

AST · строки 11–16

```
13 Ветка препроцессора — #if DO_CHECK
14   Вызывает check(TelemetryRouterReentrancyGuard == 0)
```

<a id="sym-1163980"></a>

## FTelemetryRouter::FTelemetryRouter

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 18 · function

```
FTelemetryRouter::FTelemetryRouter()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1163981"></a>

## FTelemetryRouter::~FTelemetryRouter

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 22 · function

```
FTelemetryRouter::~FTelemetryRouter()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1163982"></a>

## FTelemetryRouter::Get

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 26 · function

```
FTelemetryRouter & FTelemetryRouter::Get()
```

Возвращает результат FTelemetryUtils::GetRouter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–29

```
28 Возвращает FTelemetryUtils::GetRouter()
```

<a id="sym-1163983"></a>

## FTelemetryRouter::ProvideTelemetryInternal

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 31 · function

```
void FTelemetryRouter::ProvideTelemetryInternal(FGuid Key,FMemoryView Data)
```

AST с фрагментами · строки 31–56

```
33 Вызывает CheckNotReentrant()
34 Объявляет — FReadScopeLock Lock(SinkLock);
35 Ветка препроцессора — #if DO_CHECK
36   Объявляет — TGuardValue Guard(TelemetryRouterReentrancyGuard, true);
38 Объявляет — FSinkSet* Sinks = KeyToSinks.Find(Key);
39 Если (Sinks)
41   Если (!ensureMsgf(Sinks->DataSize == Data.GetSize(), TEXT("Size mismatch mismatch with registered telemetry sink for guid %s. %" SIZE_T_X_FMT " vs %" SIZE_T_X_FMT), *Key.ToString(), Sinks->DataSize, Data.GetSize() ))
44     Завершает вызов без значения
47   Цикл — for (auto It = Sinks->Delegates.CreateIterator(); It; ++It)
49     Объявляет — bool bStillBound = It->Value(Data);
50     Если (!bStillBound)
52       Вызывает It.RemoveCurrent()
```

<a id="sym-1163984"></a>

## FTelemetryRouter::RegisterTelemetrySinkInternal

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 58 · function

```
void FTelemetryRouter::RegisterTelemetrySinkInternal(FGuid Key,SIZE_T Size,FDelegateHandle InHandle,TFunction<bool (FMemoryView)> Sink)
```

AST с фрагментами · строки 58–76

```
60 Вызывает CheckNotReentrant()
61 Объявляет — FWriteScopeLock Lock(SinkLock);
62 Ветка препроцессора — #if DO_CHECK
63   Объявляет — TGuardValue Guard(TelemetryRouterReentrancyGuard, true);
65 Объявляет — FTelemetryRouter::FSinkSet* Sinks = KeyToSinks.Find(Key);
66 Если (!Sinks)
68   Записывает в Sinks значение &KeyToSinks.Add(Key, FSinkSet(Size))
70 Если (!ensureMsgf(Sinks->DataSize == Size, TEXT("Size mismatch mismatch with registered telemetry sink for guid %s. %" SIZE_T_X_FMT " vs %" SIZE_T_X_FMT), *Key.ToString(), Sinks->DataSize, Size))
73   Завершает вызов без значения
75 Вызывает Sinks->Delegates.Add(InHandle, MoveTemp(Sink))
```

<a id="sym-1163985"></a>

## FTelemetryRouter::UnregisterTelemetrySinkInternal

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryRouter.cpp, строка 78 · function

```
void FTelemetryRouter::UnregisterTelemetrySinkInternal(FGuid Key,FDelegateHandle InHandle)
```

AST · строки 78–90

```
80 Вызывает CheckNotReentrant()
81 Объявляет — FWriteScopeLock Lock(SinkLock);
82 Ветка препроцессора — #if DO_CHECK
83   Объявляет — TGuardValue Guard(TelemetryRouterReentrancyGuard, true);
85 Объявляет — FTelemetryRouter::FSinkSet* Sinks = KeyToSinks.Find(Key);
86 Если (Sinks)
88   Вызывает Sinks->Delegates.Remove(InHandle)
```

<a id="sym-1163986"></a>

## IMPLEMENT_MODULE

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryUtils.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FTelemetryUtils,TelemetryUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1163987"></a>

## FTelemetryUtils::FTelemetryUtils

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryUtils.cpp, строка 8 · function

```
FTelemetryUtils::FTelemetryUtils()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1163988"></a>

## FTelemetryUtils::~FTelemetryUtils

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryUtils.cpp, строка 12 · function

```
FTelemetryUtils::~FTelemetryUtils()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1163989"></a>

## FTelemetryUtils::StartupModule

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryUtils.cpp, строка 16 · function

```
void FTelemetryUtils::StartupModule()
```

AST · строки 16–19

```
18 Записывает в Router значение MakeUnique<FTelemetryRouter>()
```

<a id="sym-1163990"></a>

## FTelemetryUtils::ShutdownModule

Source/Runtime/Analytics/TelemetryUtils/Private/TelemetryUtils.cpp, строка 21 · function

```
void FTelemetryUtils::ShutdownModule()
```

Передаёт управление Router.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Router.Reset()
```

<a id="sym-1163991"></a>

## UE::Telemetry::Private::GetDataKeyInternal

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 24 · function

```
auto UE::Telemetry::Private::GetDataKeyInternal()
```

AST · строки 24–34

```
26 Если (HasTelemetryID<DATA_TYPE>)
28   Возвращает DATA_TYPE::TelemetryID
30 Иначе
32   Возвращает FGuid{}
```

<a id="sym-1163992"></a>

## UE::Telemetry::Private::GetDataKey

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 37 · function

```
FGuid UE::Telemetry::Private::GetDataKey()
```

AST · строки 37–50

```
39 Операция — static_assert(HasTelemetryID<DATA_TYPE>, "Unsupported type for telemetry router, must have a static constexpr FGuid member TelemetryID");
42 Если (HasTelemetryID<DATA_TYPE>)
44   Возвращает DATA_TYPE::TelemetryID
46 Иначе
48   Возвращает FGuid{}
```

<a id="sym-1163993"></a>

## FTelemetryRouter::FTelemetryRouter

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 72 · prototype

```
FTelemetryRouter::FTelemetryRouter()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163980)

<a id="sym-1163994"></a>

## FTelemetryRouter::~FTelemetryRouter

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 73 · prototype

```
FTelemetryRouter::~FTelemetryRouter()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163981)

<a id="sym-1163995"></a>

## FTelemetryRouter::Get

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 75 · prototype

```
FTelemetryRouter & FTelemetryRouter::Get()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163982)

<a id="sym-1163996"></a>

## FTelemetryRouter::ProvideTelemetry

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 83 · function

```
void FTelemetryRouter::ProvideTelemetry(const DATA_TYPE & Data)
```

AST · строки 83–86

```
85 Вызывает ProvideTelemetryInternal(UE::Telemetry::Private::GetDataKey<DATA_TYPE>(), MakeMemoryView(&Data, sizeof(DATA_TYPE)))
```

<a id="sym-1163997"></a>

## FTelemetryRouter::OnTelemetry

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 94 · function

```
FDelegateHandle FTelemetryRouter::OnTelemetry(TDelegate<void (const DATA_TYPE &)> Sink)
```

AST · строки 94–103

```
96 Вызывает check(Sink.IsBound())
97 Объявляет — FDelegateHandle Handle = Sink.GetHandle();
98 Вызывает RegisterTelemetrySinkInternal(UE::Telemetry::Private::GetDataKey<DATA_TYPE>(), sizeof(DATA_TYPE), Handle, [Sink=MoveTemp(Sink)](FMemoryView Data) -> bool { return Sink.ExecuteIfBound(*reinterpret_cast<const DATA_TYPE*>(Data.GetData())); })
102 Возвращает Handle
```

<a id="sym-1163998"></a>

## FTelemetryRouter::OnTelemetry::__anon12ba78ea0102

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 99 · function

```
bool FTelemetryRouter::OnTelemetry::__anon12ba78ea0102(FMemoryView Data)
```

Лямбда AST · строки 99–101

```
99 Захват лямбды — [Sink=MoveTemp(Sink)]
100 Возвращает Sink.ExecuteIfBound(*reinterpret_cast<const DATA_TYPE*>(Data.GetData()))
```

<a id="sym-1163999"></a>

## FTelemetryRouter::OnTelemetry

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 113 · function

```
FDelegateHandle FTelemetryRouter::OnTelemetry(CALLABLE && Sink)
```

AST · строки 113–122

```
115 Объявляет — FDelegateHandle Handle{ FDelegateHandle::GenerateNewHandle };
116 Вызывает RegisterTelemetrySinkInternal(UE::Telemetry::Private::GetDataKey<DATA_TYPE>(), sizeof(DATA_TYPE), Handle, [Sink=MoveTemp(Sink)](FMemoryView Data) -> bool { Sink(*reinterpret_cast<const DATA_TYPE*>(Data.GetData())); return true; })
121 Возвращает Handle
```

<a id="sym-1164000"></a>

## FTelemetryRouter::OnTelemetry::__anon12ba78ea0202

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 117 · function

```
bool FTelemetryRouter::OnTelemetry::__anon12ba78ea0202(FMemoryView Data)
```

Лямбда AST · строки 117–120

```
117 Захват лямбды — [Sink=MoveTemp(Sink)]
118 Вызывает Sink(*reinterpret_cast<const DATA_TYPE*>(Data.GetData()))
119 Возвращает true
```

