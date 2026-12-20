# Записи 461001–462000

[По модулям](README.md) · [Предыдущий том](symbols-0461.md) · [Следующий том](symbols-0463.md)

<a id="sym-461001"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::GetDetailsWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 402 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::GetDetailsWidget(EMediaImageViewerPosition InPosition) const
```

AST · строки 402–405

```
404 Возвращает ImageDetails[static_cast<int32>(InPosition)].ToSharedRef()
```

<a id="sym-461002"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::OnSaveToLibraryClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 407 · function

```
FReply UE::MediaViewer::Private::SMediaViewerToolbar::OnSaveToLibraryClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FReply::Handled()
```

<a id="sym-461003"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::GetBackgroundTextureSettingsWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.cpp, строка 412 · function

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::GetBackgroundTextureSettingsWidget() const
```

Возвращает результат MediaViewerSettingsWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает MediaViewerSettingsWidget.ToSharedRef()
```

<a id="sym-461004"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 26 · function

```
UE::MediaViewer::Private::SMediaViewerToolbar::SLATE_DECLARE_WIDGET(SMediaViewerToolbar,SCompoundWidget)
```

Границы Ctags · строки 26–29

```
29 Пустое тело функции.
```

<a id="sym-461005"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::SMediaViewerToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 33 · prototype

```
UE::MediaViewer::Private::SMediaViewerToolbar::SMediaViewerToolbar()
```

[Разбор связанной реализации](symbols-0461.md#sym-460987)

<a id="sym-461006"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::~SMediaViewerToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 35 · prototype

```
UE::MediaViewer::Private::SMediaViewerToolbar::~SMediaViewerToolbar()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461007"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 37 · prototype

```
void UE::MediaViewer::Private::SMediaViewerToolbar::Construct(const FArguments & InArgs,const TSharedRef<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0461.md#sym-460989)

<a id="sym-461008"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 40 · prototype

```
void UE::MediaViewer::Private::SMediaViewerToolbar::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0461.md#sym-460990)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-461009"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeSideToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::MakeSideToolbar(EMediaImageViewerPosition InPosition,FName InToolbarName)
```

[Разбор связанной реализации](symbols-0461.md#sym-460998)

<a id="sym-461010"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::MakeCenterToolbar()
```

[Разбор связанной реализации](symbols-0461.md#sym-460991)

<a id="sym-461011"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::GetBackgroundTextureSettingsWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::GetBackgroundTextureSettingsWidget() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461003)

<a id="sym-461012"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::GetScaleMenuLabel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 55 · prototype

```
FText UE::MediaViewer::Private::SMediaViewerToolbar::GetScaleMenuLabel(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460999)

<a id="sym-461013"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::MakeScaleMenu

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::MakeScaleMenu(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-461000)

<a id="sym-461014"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::GetDetailsWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 58 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::Private::SMediaViewerToolbar::GetDetailsWidget(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461001)

<a id="sym-461015"></a>

## UE::MediaViewer::Private::SMediaViewerToolbar::OnSaveToLibraryClicked

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/SMediaViewerToolbar.h, строка 60 · prototype

```
FReply UE::MediaViewer::Private::SMediaViewerToolbar::OnSaveToLibraryClicked()
```

[Разбор связанной реализации](symbols-0462.md#sym-461002)

<a id="sym-461016"></a>

## FStrongSlateImageBrush::FStrongSlateImageBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/StrongSlateImageBrush.cpp, строка 5 · function

```
FStrongSlateImageBrush::FStrongSlateImageBrush(UObject * InResourceObject,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType)
```

AST · строки 5–10

```
7 Инициализирует — : FSlateImageBrush(InResourceObject, InImageSize, InTint, InTiling, InImageType) , ResourceObjectPtr(InResourceObject)
9 Пустое тело функции.
```

<a id="sym-461017"></a>

## FStrongSlateImageBrush::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/StrongSlateImageBrush.cpp, строка 12 · function

```
FString FStrongSlateImageBrush::GetReferencerName() const
```

AST · строки 12–16

```
14 Объявляет — static const FString ReferencerName = TEXT("StrongSlateImageBrush");
15 Возвращает ReferencerName
```

<a id="sym-461018"></a>

## FStrongSlateImageBrush::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/StrongSlateImageBrush.cpp, строка 18 · function

```
void FStrongSlateImageBrush::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 18–24

```
20 Если (ResourceObjectPtr)
22   Вызывает InCollector.AddReferencedObject(ResourceObjectPtr)
```

<a id="sym-461019"></a>

## FStrongSlateImageBrush::FStrongSlateImageBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/StrongSlateImageBrush.h, строка 13 · prototype

```
FStrongSlateImageBrush::FStrongSlateImageBrush(UObject * InResourceObject,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint=FSlateColor (FLinearColor (1,1,1,1)),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

[Разбор связанной реализации](symbols-0462.md#sym-461016)

<a id="sym-461020"></a>

## FStrongSlateImageBrush::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/StrongSlateImageBrush.h, строка 19 · prototype

```
FString FStrongSlateImageBrush::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461017)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-461021"></a>

## FStrongSlateImageBrush::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/Widgets/StrongSlateImageBrush.h, строка 20 · prototype

```
void FStrongSlateImageBrush::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0462.md#sym-461018)

<a id="sym-461022"></a>

## UE::MediaViewer::IMediaViewerModule::Get

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 33 · function

```
IMediaViewerModule & UE::MediaViewer::IMediaViewerModule::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::GetModuleChecked<IMediaViewerModule>("MediaViewer")
```

<a id="sym-461023"></a>

## UE::MediaViewer::IMediaViewerModule::IsFactoryRegistered

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 42 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::IsFactoryRegistered(FName InFactoryName) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461024"></a>

## UE::MediaViewer::IMediaViewerModule::HasFactoryFor

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 43 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::HasFactoryFor(const FAssetData & InAssetData) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461025"></a>

## UE::MediaViewer::IMediaViewerModule::HasFactoryFor

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 44 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::HasFactoryFor(UObject * InObject) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461026"></a>

## UE::MediaViewer::IMediaViewerModule::RegisterFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 45 · prototype

```
void UE::MediaViewer::IMediaViewerModule::RegisterFactory(FName InFactoryName,const TSharedRef<IMediaImageViewerFactory> & InFactory)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461027"></a>

## UE::MediaViewer::IMediaViewerModule::UnregisterFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 46 · prototype

```
void UE::MediaViewer::IMediaViewerModule::UnregisterFactory(FName InFactoryName)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461028"></a>

## UE::MediaViewer::IMediaViewerModule::OpenTab

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 53 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::OpenTab()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461029"></a>

## UE::MediaViewer::IMediaViewerModule::OpenTab

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 56 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::OpenTab(const FMediaViewerArgs & InMediaViewerArgs)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461030"></a>

## UE::MediaViewer::IMediaViewerModule::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 59 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::IMediaViewerModule::GetLibrary() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461031"></a>

## UE::MediaViewer::IMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 61 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaViewerModule::CreateLibraryItem(const FAssetData & InAssetData) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461032"></a>

## UE::MediaViewer::IMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 62 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaViewerModule::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461033"></a>

## UE::MediaViewer::IMediaViewerModule::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 63 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaViewerModule::CreateLibraryItem(FName InItemType,const FMediaViewerLibraryItem & InSavedItem) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461034"></a>

## UE::MediaViewer::IMediaViewerModule::HasImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 65 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::HasImage(EMediaImageViewerPosition InPosition) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461035"></a>

## UE::MediaViewer::IMediaViewerModule::GetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 66 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::IMediaViewerModule::GetImage(EMediaImageViewerPosition InPosition) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461036"></a>

## UE::MediaViewer::IMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 72 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,const FAssetData & InAssetData)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461037"></a>

## UE::MediaViewer::IMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 73 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,UObject * InObject)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461038"></a>

## UE::MediaViewer::IMediaViewerModule::SetImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 74 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::SetImage(EMediaImageViewerPosition InPosition,const TSharedRef<FMediaImageViewer> InImageViewer)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461039"></a>

## UE::MediaViewer::IMediaViewerModule::ClearImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 75 · prototype

```
bool UE::MediaViewer::IMediaViewerModule::ClearImage(EMediaImageViewerPosition InPosition)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461040"></a>

## UE::MediaViewer::IMediaViewerModule::CreateMediaViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 82 · prototype

```
TSharedRef<SMediaViewerTab> UE::MediaViewer::IMediaViewerModule::CreateMediaViewer(const FMediaViewerArgs & InMediaViewerArgs)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461041"></a>

## UE::MediaViewer::IMediaViewerModule::CreateLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 85 · prototype

```
TSharedRef<IMediaViewerLibraryWidget> UE::MediaViewer::IMediaViewerModule::CreateLibrary(const IMediaViewerLibraryWidget::FArgs & InArgs)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461042"></a>

## UE::MediaViewer::IMediaViewerModule::OpenStandaloneTab

Plugins/Media/MediaViewer/Source/MediaViewer/Public/IMediaViewerModule.h, строка 90 · prototype

```
TSharedPtr<SDockTab> UE::MediaViewer::IMediaViewerModule::OpenStandaloneTab()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461043"></a>

## UE::MediaViewer::IMediaImageViewerFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 24 · prototype

```
bool UE::MediaViewer::IMediaImageViewerFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461044"></a>

## UE::MediaViewer::IMediaImageViewerFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 26 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::IMediaImageViewerFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461045"></a>

## UE::MediaViewer::IMediaImageViewerFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 28 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaImageViewerFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461046"></a>

## UE::MediaViewer::IMediaImageViewerFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 31 · prototype

```
bool UE::MediaViewer::IMediaImageViewerFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461047"></a>

## UE::MediaViewer::IMediaImageViewerFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 33 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::IMediaImageViewerFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461048"></a>

## UE::MediaViewer::IMediaImageViewerFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 35 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaImageViewerFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461049"></a>

## UE::MediaViewer::IMediaImageViewerFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 38 · prototype

```
bool UE::MediaViewer::IMediaImageViewerFactory::SupportsItemType(FName InItemType) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461050"></a>

## UE::MediaViewer::IMediaImageViewerFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/IMediaImageViewerFactory.h, строка 40 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaImageViewerFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461051"></a>

## FMediaImagePaintSettings::GetMipOverride

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 164 · function

```
TOptional<uint8> FMediaImagePaintSettings::GetMipOverride() const
```

AST · строки 164–172

```
166 Если (bEnableMipOverride)
168   Возвращает MipOverride
171 Возвращает {}
```

<a id="sym-461052"></a>

## FMediaImagePaintSettings::GetMipLevel

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 175 · function

```
uint8 FMediaImagePaintSettings::GetMipLevel() const
```

AST · строки 175–178

```
177 Возвращает GetMipOverride().Get(0)
```

<a id="sym-461053"></a>

## UE::MediaViewer::FMediaImageViewer::GetObjectDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 282 · prototype

```
FText UE::MediaViewer::FMediaImageViewer::GetObjectDisplayName(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0460.md#sym-459653)

Комментарий исходника

```
Given an object, tries to fetch a nice display name for it.
If it's contained within an actor, it will return the actor's label / name.
Otherwise it returns the object's name.
```

<a id="sym-461054"></a>

## UE::MediaViewer::FMediaImageViewer::FMediaImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 284 · prototype

```
UE::MediaViewer::FMediaImageViewer::FMediaImageViewer(const FMediaImageViewerInfo & InImageInfo)
```

[Разбор связанной реализации](symbols-0460.md#sym-459654)

<a id="sym-461055"></a>

## UE::MediaViewer::FMediaImageViewer::~FMediaImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 286 · prototype

```
UE::MediaViewer::FMediaImageViewer::~FMediaImageViewer()
```

Явное объявление · строки 286–286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461056"></a>

## UE::MediaViewer::FMediaImageViewer::GetInfo

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 288 · function

```
const FMediaImageViewerInfo & UE::MediaViewer::FMediaImageViewer::GetInfo() const
```

Границы Ctags · строки 288–288

```
288 Возвращает ImageInfo
```

<a id="sym-461057"></a>

## UE::MediaViewer::FMediaImageViewer::IsValid

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 290 · function

```
bool UE::MediaViewer::FMediaImageViewer::IsValid() const
```

Возвращает результат ImageInfo.Id.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает ImageInfo.Id.IsValid()
```

<a id="sym-461058"></a>

## UE::MediaViewer::FMediaImageViewer::SupportsMip

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 292 · function

```
bool UE::MediaViewer::FMediaImageViewer::SupportsMip() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 292–292

```
292 Возвращает true
```

<a id="sym-461059"></a>

## UE::MediaViewer::FMediaImageViewer::UpdateId

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 299 · prototype

```
void UE::MediaViewer::FMediaImageViewer::UpdateId(const FGuid & InId)
```

[Разбор связанной реализации](symbols-0460.md#sym-459655)

Комментарий исходника

```
Called, for instance, when an image is dropped into the viewer and it creates an image viewer,
but the image already exists in the library. This image viewer should have its id updated to 
reflect the id already in the library.
```

<a id="sym-461060"></a>

## UE::MediaViewer::FMediaImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 301 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::FMediaImageViewer::CreateLibraryItem() const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461061"></a>

## UE::MediaViewer::FMediaImageViewer::GetPanelSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 303 · function

```
const FMediaImageViewerPanelSettings & UE::MediaViewer::FMediaImageViewer::GetPanelSettings() const
```

Границы Ctags · строки 303–303

```
303 Возвращает PanelSettings
```

<a id="sym-461062"></a>

## UE::MediaViewer::FMediaImageViewer::GetPanelSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 304 · function

```
FMediaImageViewerPanelSettings & UE::MediaViewer::FMediaImageViewer::GetPanelSettings()
```

Границы Ctags · строки 304–304

```
304 Возвращает PanelSettings
```

<a id="sym-461063"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 306 · function

```
const FMediaImagePaintSettings & UE::MediaViewer::FMediaImageViewer::GetPaintSettings() const
```

Границы Ctags · строки 306–306

```
306 Возвращает PaintSettings
```

<a id="sym-461064"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintSettings

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 307 · function

```
FMediaImagePaintSettings & UE::MediaViewer::FMediaImageViewer::GetPaintSettings()
```

Границы Ctags · строки 307–307

```
307 Возвращает PaintSettings
```

<a id="sym-461065"></a>

## UE::MediaViewer::FMediaImageViewer::InitBackgroundTexture

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 309 · prototype

```
void UE::MediaViewer::FMediaImageViewer::InitBackgroundTexture()
```

[Разбор связанной реализации](symbols-0460.md#sym-459666)

<a id="sym-461066"></a>

## UE::MediaViewer::FMediaImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 311 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::FMediaImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461067"></a>

## UE::MediaViewer::FMediaImageViewer::Paint

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 314 · prototype

```
void UE::MediaViewer::FMediaImageViewer::Paint(FMediaImageSlatePaintParams & InPaintParams)
```

[Разбор связанной реализации](symbols-0460.md#sym-459667)

Комментарий исходника

```
Paint the panel and image on to the viewer.
```

<a id="sym-461068"></a>

## UE::MediaViewer::FMediaImageViewer::Paint

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 317 · prototype

```
void UE::MediaViewer::FMediaImageViewer::Paint(const FMediaImageCanvasPaintParams & InPaintParams)
```

[Разбор связанной реализации](symbols-0460.md#sym-459671)

Комментарий исходника

```
Paint the panel and image to a canvas.
```

<a id="sym-461069"></a>

## UE::MediaViewer::FMediaImageViewer::ExtendToolbar

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 323 · function

```
void UE::MediaViewer::FMediaImageViewer::ExtendToolbar(const TSharedRef<FExtender> & InOutToolbarExtender)
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-461070"></a>

## UE::MediaViewer::FMediaImageViewer::ExtendStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 329 · function

```
void UE::MediaViewer::FMediaImageViewer::ExtendStatusBar(FMediaImageStatusBarExtender & InOutStatusBarExtender)
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-461071"></a>

## UE::MediaViewer::FMediaImageViewer::GetOverlayWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 338 · function

```
TSharedPtr<SWidget> UE::MediaViewer::FMediaImageViewer::GetOverlayWidget(EMediaImageViewerPosition InPosition,const TSharedPtr<FMediaViewerDelegates> & InDelegates)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 338–338

```
338 Возвращает nullptr
```

<a id="sym-461072"></a>

## UE::MediaViewer::FMediaImageViewer::OnTrackingStarted

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 347 · function

```
bool UE::MediaViewer::FMediaImageViewer::OnTrackingStarted(const FInputEventState & InInputState,const FIntPoint & InMousePosition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 347–347

```
347 Возвращает false
```

<a id="sym-461073"></a>

## UE::MediaViewer::FMediaImageViewer::OnTrackingStopped

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 354 · function

```
void UE::MediaViewer::FMediaImageViewer::OnTrackingStopped(const FIntPoint & InMousePosition)
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-461074"></a>

## UE::MediaViewer::FMediaImageViewer::OnMouseMove

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 362 · function

```
void UE::MediaViewer::FMediaImageViewer::OnMouseMove(const FVector2D & InMousePosition)
```

AST · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-461075"></a>

## UE::MediaViewer::FMediaImageViewer::OnKeyPressed

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 371 · function

```
bool UE::MediaViewer::FMediaImageViewer::OnKeyPressed(const FInputKeyEventArgs & InEventArgs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 371–371

```
371 Возвращает false
```

<a id="sym-461076"></a>

## UE::MediaViewer::FMediaImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 376 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::FMediaImageViewer::GetCustomSettingsOnScope() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 376–376

```
376 Возвращает nullptr
```

<a id="sym-461077"></a>

## UE::MediaViewer::FMediaImageViewer::IsMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 379 · prototype

```
bool UE::MediaViewer::FMediaImageViewer::IsMirrored(EMediaImageMirrorPlane InPlane) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459658)

Комментарий исходника

```
Returns true if the image is mirrored on the given axis.
```

<a id="sym-461078"></a>

## UE::MediaViewer::FMediaImageViewer::SetMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 382 · prototype

```
void UE::MediaViewer::FMediaImageViewer::SetMirrored(EMediaImageMirrorPlane InPlane,bool bInSet)
```

[Разбор связанной реализации](symbols-0460.md#sym-459659)

Комментарий исходника

```
Use to set mirror flag, don't set directly!
```

<a id="sym-461079"></a>

## UE::MediaViewer::FMediaImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 385 · function

```
void UE::MediaViewer::FMediaImageViewer::OnMirrored()
```

Границы Ctags · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-461080"></a>

## UE::MediaViewer::FMediaImageViewer::GetViewerCenter

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 388 · prototype

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetViewerCenter(const FVector2D & InViewerSize) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459660)

Комментарий исходника

```
Returns the center of the viewer, not necessarily the center of the splitter it's contained within.
```

<a id="sym-461081"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintOffsetForViewerCenter

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 391 · prototype

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetPaintOffsetForViewerCenter(const FVector2D & InViewerSize) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459661)

Комментарий исходника

```
Returns the location of the top-left corner of the image for it to be painted in the centre of the viewer.
```

<a id="sym-461082"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 394 · prototype

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetPaintOffset(const FVector2D & InViewerSize,const FVector2D & InViewerPosition) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459662)

Комментарий исходника

```
Applies paint settings to the default center position.
```

<a id="sym-461083"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintSize

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 397 · prototype

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetPaintSize() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459663)

Комментарий исходника

```
Returns the size of the image, including things like scale.
```

<a id="sym-461084"></a>

## UE::MediaViewer::FMediaImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 400 · function

```
bool UE::MediaViewer::FMediaImageViewer::OnOwnerCleanup(UObject * InObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 400–403

```
402 Возвращает false
```

<a id="sym-461085"></a>

## UE::MediaViewer::FMediaImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 406 · prototype

```
void UE::MediaViewer::FMediaImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0460.md#sym-459656)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-461086"></a>

## UE::MediaViewer::FMediaImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 410 · prototype

```
void UE::MediaViewer::FMediaImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459657)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-461087"></a>

## UE::MediaViewer::FMediaImageViewer::UpdateMipBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 434 · prototype

```
bool UE::MediaViewer::FMediaImageViewer::UpdateMipBrush()
```

[Разбор связанной реализации](symbols-0460.md#sym-459664)

Комментарий исходника

```
Refreshes MipAdjustedRenderTarget / MipAdjustedBrush for the current mip level.
Returns true if the brush is drawable this frame. False is "skip this frame" - it covers
transient cases like the mip material's shaders still compiling, where bInvalidatedMipTexture
stays true so the next paint retries. Callers should fall back to plain Brush, not treat
false as fatal.
```

<a id="sym-461088"></a>

## UE::MediaViewer::FMediaImageViewer::CreateSlateClippingZone

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 436 · prototype

```
FSlateClippingZone UE::MediaViewer::FMediaImageViewer::CreateSlateClippingZone(const FSlateRect & InCullingRect,float InDPIScale,const FVector2D & InViewerPosition,EOrientation InOrientation,const FFloatRange & InUVRange) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459665)

<a id="sym-461089"></a>

## UE::MediaViewer::FMediaImageViewer::PaintPanel

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 439 · prototype

```
void UE::MediaViewer::FMediaImageViewer::PaintPanel(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459668)

<a id="sym-461090"></a>

## UE::MediaViewer::FMediaImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 441 · prototype

```
void UE::MediaViewer::FMediaImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459669)

<a id="sym-461091"></a>

## UE::MediaViewer::FMediaImageViewer::PaintPixelGrid

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 444 · prototype

```
void UE::MediaViewer::FMediaImageViewer::PaintPixelGrid(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459670)

Комментарий исходника

```
Draws a pixel boundary grid over the image when nearest-neighbor filtering is active.
```

<a id="sym-461092"></a>

## UE::MediaViewer::FMediaImageViewer::PaintPanel

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 446 · prototype

```
void UE::MediaViewer::FMediaImageViewer::PaintPanel(const FMediaImageCanvasPaintParams & InPaintParams,const FMediaImageCanvasPaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459672)

<a id="sym-461093"></a>

## UE::MediaViewer::FMediaImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Public/ImageViewer/MediaImageViewer.h, строка 448 · prototype

```
void UE::MediaViewer::FMediaImageViewer::PaintImage(const FMediaImageCanvasPaintParams & InPaintParams,const FMediaImageCanvasPaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459673)

<a id="sym-461094"></a>

## UE::MediaViewer::IMediaViewerLibrary::FGroupItem::operator ==

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 32 · function

```
bool UE::MediaViewer::IMediaViewerLibrary::FGroupItem::operator ==(const FGroupItem & InOther) const
```

AST · строки 32–36

```
34 Возвращает GroupId == InOther.GroupId && ItemId == InOther.ItemId
```

<a id="sym-461095"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetTypeHash

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 38 · function

```
int32 UE::MediaViewer::IMediaViewerLibrary::GetTypeHash(const IMediaViewerLibrary::FGroupItem & InGroupItem)
```

AST · строки 38–44

```
40 Возвращает HashCombineFast( GetTypeHash(InGroupItem.GroupId), GetTypeHash(InGroupItem.ItemId) )
```

<a id="sym-461096"></a>

## UE::MediaViewer::IMediaViewerLibrary::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 57 · prototype

```
UE::MediaViewer::IMediaViewerLibrary::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnChanged,TSharedRef<IMediaViewerLibrary>,EChangeType) const
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged,TSharedRef<IMediaViewerLibrary>,EChangeType) const. Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-461097"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetHistoryGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 67 · prototype

```
const FGuid & UE::MediaViewer::IMediaViewerLibrary::GetHistoryGroupId() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461098"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetSnapshotsGroupId

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 72 · prototype

```
const FGuid & UE::MediaViewer::IMediaViewerLibrary::GetSnapshotsGroupId() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461099"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetGroups

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 77 · prototype

```
const TArray<TSharedRef<const FMediaViewerLibraryGroup>> & UE::MediaViewer::IMediaViewerLibrary::GetGroups() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461100"></a>

## UE::MediaViewer::IMediaViewerLibrary::AddGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 84 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::AddGroup(const TSharedRef<FMediaViewerLibraryGroup> & InNewGroup)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461101"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 91 · prototype

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::IMediaViewerLibrary::GetGroup(const FGuid & InGroupId) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461102"></a>

## UE::MediaViewer::IMediaViewerLibrary::EmptyGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 97 · prototype

```
int32 UE::MediaViewer::IMediaViewerLibrary::EmptyGroup(const FGuid & InGroupId)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461103"></a>

## UE::MediaViewer::IMediaViewerLibrary::RemoveInvalidGroupItems

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 102 · prototype

```
void UE::MediaViewer::IMediaViewerLibrary::RemoveInvalidGroupItems(const FGuid & InGroup)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461104"></a>

## UE::MediaViewer::IMediaViewerLibrary::CanRemoveGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 107 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::CanRemoveGroup(const FGuid & InGroupIdToRemove) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461105"></a>

## UE::MediaViewer::IMediaViewerLibrary::RemoveGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 114 · prototype

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::IMediaViewerLibrary::RemoveGroup(const FGuid & InGroupIdToRemove)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461106"></a>

## UE::MediaViewer::IMediaViewerLibrary::FindItemByValue

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 119 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaViewerLibrary::FindItemByValue(FName InItemType,const FString & InStringValue) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461107"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 126 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaViewerLibrary::GetItem(const FGuid & InItemId) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461108"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetItemGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 133 · prototype

```
TSharedPtr<FMediaViewerLibraryGroup> UE::MediaViewer::IMediaViewerLibrary::GetItemGroup(const FGuid & InItemId) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461109"></a>

## UE::MediaViewer::IMediaViewerLibrary::AddItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 139 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::AddItem(const TSharedRef<FMediaViewerLibraryItem> & InNewItem)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461110"></a>

## UE::MediaViewer::IMediaViewerLibrary::AddItemToGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 148 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::AddItemToGroup(const TSharedRef<FMediaViewerLibraryItem> & InNewItem,TOptional<FGuid> InTargetGroupId={},int32 InIndex=INDEX_NONE)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461111"></a>

## UE::MediaViewer::IMediaViewerLibrary::AddItemBelowItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 157 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::AddItemBelowItem(const TSharedRef<FMediaViewerLibraryItem> & InNewItem,const FGroupItem & InTargetItem)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461112"></a>

## UE::MediaViewer::IMediaViewerLibrary::MoveItemToGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 166 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::MoveItemToGroup(const FGroupItem & InItemToMove,const FGuid & InTargetGroupId,int32 InIndex=INDEX_NONE)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461113"></a>

## UE::MediaViewer::IMediaViewerLibrary::MoveItemWithinGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 174 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::MoveItemWithinGroup(const FGroupItem & InItemToMove,int32 InIndex)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461114"></a>

## UE::MediaViewer::IMediaViewerLibrary::MoveItemBelowItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 182 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::MoveItemBelowItem(const FGroupItem & InItemToMove,const FGroupItem & InTargetItem)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461115"></a>

## UE::MediaViewer::IMediaViewerLibrary::CanRemoveItemFromGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 187 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::CanRemoveItemFromGroup(const FGroupItem & InItemToRemove) const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461116"></a>

## UE::MediaViewer::IMediaViewerLibrary::RemoveItemFromGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 192 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::RemoveItemFromGroup(const FGroupItem & InItemToRemove)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461117"></a>

## UE::MediaViewer::IMediaViewerLibrary::CanRemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 197 · prototype

```
bool UE::MediaViewer::IMediaViewerLibrary::CanRemoveItem(const FGuid & InItemIdToRemove) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461118"></a>

## UE::MediaViewer::IMediaViewerLibrary::RemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 202 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::IMediaViewerLibrary::RemoveItem(const FGuid & InItemIdToRemove)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461119"></a>

## UE::MediaViewer::IMediaViewerLibrary::GetOnChanged

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/IMediaViewerLibrary.h, строка 207 · prototype

```
FOnChanged::RegistrationType & UE::MediaViewer::IMediaViewerLibrary::GetOnChanged()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461120"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::DECLARE_DELEGATE_RetVal

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryDynamicGroup.h, строка 20 · prototype

```
UE::MediaViewer::FMediaViewerLibraryDynamicGroup::DECLARE_DELEGATE_RetVal(TArray<TSharedRef<FMediaViewerLibraryItem>>,FGenerateItems)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<TSharedRef<FMediaViewerLibraryItem>>,FGenerateItems). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-461121"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::FMediaViewerLibraryDynamicGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryDynamicGroup.h, строка 25 · prototype

```
UE::MediaViewer::FMediaViewerLibraryDynamicGroup::FMediaViewerLibraryDynamicGroup(const TSharedRef<IMediaViewerLibrary> & InLibrary,const FGuid & InId,const FText & InName,const FText & InToolTip,FGenerateItems InItemGenerator)
```

[Разбор связанной реализации](symbols-0461.md#sym-460127)

<a id="sym-461122"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::~FMediaViewerLibraryDynamicGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryDynamicGroup.h, строка 28 · prototype

```
UE::MediaViewer::FMediaViewerLibraryDynamicGroup::~FMediaViewerLibraryDynamicGroup()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461123"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::UpdateItems

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryDynamicGroup.h, строка 30 · prototype

```
void UE::MediaViewer::FMediaViewerLibraryDynamicGroup::UpdateItems()
```

[Разбор связанной реализации](symbols-0461.md#sym-460128)

<a id="sym-461124"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetOnItemsUpdated

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryDynamicGroup.h, строка 32 · prototype

```
FSimpleMulticastDelegate::RegistrationType & UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetOnItemsUpdated()
```

[Разбор связанной реализации](symbols-0461.md#sym-460129)

<a id="sym-461125"></a>

## UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetUpdatedIs

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryDynamicGroup.h, строка 39 · prototype

```
TOptional<TArray<FGuid>> UE::MediaViewer::FMediaViewerLibraryDynamicGroup::GetUpdatedIs(const TArray<FGuid> & InCurrentIds)
```

[Разбор связанной реализации](symbols-0461.md#sym-460130)

<a id="sym-461126"></a>

## FMediaViewerLibraryEntry::FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 39 · prototype

```
FMediaViewerLibraryEntry::FMediaViewerLibraryEntry()
```

[Разбор связанной реализации](symbols-0461.md#sym-460131)

<a id="sym-461127"></a>

## FMediaViewerLibraryEntry::FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 40 · prototype

```
FMediaViewerLibraryEntry::FMediaViewerLibraryEntry(const FText & InName,const FText & InToolTip)
```

[Разбор связанной реализации](symbols-0461.md#sym-460132)

<a id="sym-461128"></a>

## FMediaViewerLibraryEntry::FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 41 · prototype

```
FMediaViewerLibraryEntry::FMediaViewerLibraryEntry(const FGuid & InId,const FText & InName,const FText & InToolTip)
```

[Разбор связанной реализации](symbols-0461.md#sym-460133)

<a id="sym-461129"></a>

## FMediaViewerLibraryEntry::~FMediaViewerLibraryEntry

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 43 · prototype

```
FMediaViewerLibraryEntry::~FMediaViewerLibraryEntry()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461130"></a>

## FMediaViewerLibraryEntry::GetId

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 45 · prototype

```
const FGuid & FMediaViewerLibraryEntry::GetId() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460134)

<a id="sym-461131"></a>

## FMediaViewerLibraryEntry::InvalidateId

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 47 · prototype

```
void FMediaViewerLibraryEntry::InvalidateId()
```

[Разбор связанной реализации](symbols-0461.md#sym-460135)

<a id="sym-461132"></a>

## FMediaViewerLibraryEntry::GetEntryType

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 49 · function

```
UE::MediaViewer::EMediaViewerLibraryEntryType FMediaViewerLibraryEntry::GetEntryType() const
```

AST · строки 49–49

```
49 Возвращает UE::MediaViewer::EMediaViewerLibraryEntryType::Invalid
```

<a id="sym-461133"></a>

## FMediaViewerLibraryEntry::operator ==

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 51 · function

```
bool FMediaViewerLibraryEntry::operator ==(const FMediaViewerLibraryEntry & InOther) const
```

AST · строки 51–55

```
53 Возвращает GetEntryType() == InOther.GetEntryType() && Id == InOther.GetId()
```

<a id="sym-461134"></a>

## GetTypeHash

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryEntry.h, строка 63 · function

```
int32 GetTypeHash(const FMediaViewerLibraryEntry & InEntry)
```

AST · строки 63–66

```
65 Возвращает GetTypeHash(InEntry.GetId())
```

<a id="sym-461135"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 30 · prototype

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup()
```

[Разбор связанной реализации](symbols-0461.md#sym-460136)

<a id="sym-461136"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 31 · prototype

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup(const FText & InName,const FText & InToolTip,bool bDynamic)
```

[Разбор связанной реализации](symbols-0461.md#sym-460137)

<a id="sym-461137"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 32 · prototype

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bDynamic)
```

[Разбор связанной реализации](symbols-0461.md#sym-460138)

<a id="sym-461138"></a>

## FMediaViewerLibraryGroup::FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 33 · prototype

```
FMediaViewerLibraryGroup::FMediaViewerLibraryGroup(FPrivateToken && InPrivateToken,const FMediaViewerLibraryGroup & InSavedGroup)
```

[Разбор связанной реализации](symbols-0461.md#sym-460139)

<a id="sym-461139"></a>

## FMediaViewerLibraryGroup::~FMediaViewerLibraryGroup

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 35 · prototype

```
FMediaViewerLibraryGroup::~FMediaViewerLibraryGroup()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461140"></a>

## FMediaViewerLibraryGroup::GetItems

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 37 · prototype

```
const TArray<FGuid> & FMediaViewerLibraryGroup::GetItems() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460140)

<a id="sym-461141"></a>

## FMediaViewerLibraryGroup::AddItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 40 · prototype

```
int32 FMediaViewerLibraryGroup::AddItem(const FGuid & InItemUd,int32 InIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0461.md#sym-460141)

Комментарий исходника

```
Returns the index the item was added to in the list.
```

<a id="sym-461142"></a>

## FMediaViewerLibraryGroup::FindItemIndex

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 42 · prototype

```
int32 FMediaViewerLibraryGroup::FindItemIndex(const FGuid & InItemId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460142)

<a id="sym-461143"></a>

## FMediaViewerLibraryGroup::ContainsItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 44 · prototype

```
bool FMediaViewerLibraryGroup::ContainsItem(const FGuid & InItemId) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460143)

<a id="sym-461144"></a>

## FMediaViewerLibraryGroup::RemoveItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 46 · prototype

```
bool FMediaViewerLibraryGroup::RemoveItem(const FGuid & InItemId)
```

[Разбор связанной реализации](symbols-0461.md#sym-460144)

<a id="sym-461145"></a>

## FMediaViewerLibraryGroup::RemoveItemAt

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 48 · prototype

```
bool FMediaViewerLibraryGroup::RemoveItemAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-0461.md#sym-460145)

<a id="sym-461146"></a>

## FMediaViewerLibraryGroup::Empty

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 51 · prototype

```
int32 FMediaViewerLibraryGroup::Empty()
```

[Разбор связанной реализации](symbols-0461.md#sym-460146)

Комментарий исходника

```
Returns the number of elements removed.
```

<a id="sym-461147"></a>

## FMediaViewerLibraryGroup::IsDynamic

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 57 · prototype

```
bool FMediaViewerLibraryGroup::IsDynamic() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460147)

Комментарий исходника

```
If true the group's contents are generated dynamically and not saved.
Its contents can be saved to the history group or copied to other groups.
```

<a id="sym-461148"></a>

## FMediaViewerLibraryGroup::GetEntryType

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryGroup.h, строка 60 · function

```
UE::MediaViewer::EMediaViewerLibraryEntryType FMediaViewerLibraryGroup::GetEntryType() const
```

AST · строки 60–60

```
60 Возвращает UE::MediaViewer::EMediaViewerLibraryEntryType::Group
```

<a id="sym-461149"></a>

## FMediaViewerLibraryItem::LoadAssetFromString

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 39 · function

```
InObjectType * FMediaViewerLibraryItem::LoadAssetFromString(const FString & InString)
```

AST · строки 39–47

```
41 Если (InString.IsEmpty())
43   Возвращает nullptr
46 Возвращает LoadObject<InObjectType>(GetTransientPackage(), *InString)
```

<a id="sym-461150"></a>

## FMediaViewerLibraryItem::FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 49 · prototype

```
FMediaViewerLibraryItem::FMediaViewerLibraryItem()
```

[Разбор связанной реализации](symbols-0461.md#sym-460168)

<a id="sym-461151"></a>

## FMediaViewerLibraryItem::FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 51 · prototype

```
FMediaViewerLibraryItem::FMediaViewerLibraryItem(const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue=TEXT (""))
```

[Разбор связанной реализации](symbols-0461.md#sym-460169)

<a id="sym-461152"></a>

## FMediaViewerLibraryItem::FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 54 · prototype

```
FMediaViewerLibraryItem::FMediaViewerLibraryItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue=TEXT (""))
```

[Разбор связанной реализации](symbols-0461.md#sym-460170)

<a id="sym-461153"></a>

## FMediaViewerLibraryItem::~FMediaViewerLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 57 · prototype

```
FMediaViewerLibraryItem::~FMediaViewerLibraryItem()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461154"></a>

## FMediaViewerLibraryItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 59 · prototype

```
FName FMediaViewerLibraryItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460171)

<a id="sym-461155"></a>

## FMediaViewerLibraryItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 61 · prototype

```
FText FMediaViewerLibraryItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460172)

<a id="sym-461156"></a>

## FMediaViewerLibraryItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 63 · prototype

```
FSlateColor FMediaViewerLibraryItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460173)

<a id="sym-461157"></a>

## FMediaViewerLibraryItem::IsTransient

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 65 · prototype

```
bool FMediaViewerLibraryItem::IsTransient() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460174)

<a id="sym-461158"></a>

## FMediaViewerLibraryItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 67 · function

```
TSharedPtr<FSlateBrush> FMediaViewerLibraryItem::CreateThumbnail()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–67

```
67 Возвращает nullptr
```

<a id="sym-461159"></a>

## FMediaViewerLibraryItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 69 · function

```
TSharedPtr<UE::MediaViewer::FMediaImageViewer> FMediaViewerLibraryItem::CreateImageViewer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–69

```
69 Возвращает nullptr
```

<a id="sym-461160"></a>

## FMediaViewerLibraryItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 71 · function

```
TSharedPtr<FMediaViewerLibraryItem> FMediaViewerLibraryItem::Clone() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–71

```
71 Возвращает nullptr
```

<a id="sym-461161"></a>

## FMediaViewerLibraryItem::GetStringValue

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 73 · prototype

```
const FString & FMediaViewerLibraryItem::GetStringValue() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460175)

<a id="sym-461162"></a>

## FMediaViewerLibraryItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 75 · function

```
TOptional<FAssetData> FMediaViewerLibraryItem::AsAsset() const
```

AST · строки 75–75

```
75 Возвращает {}
```

<a id="sym-461163"></a>

## FMediaViewerLibraryItem::GetEntryType

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 78 · function

```
UE::MediaViewer::EMediaViewerLibraryEntryType FMediaViewerLibraryItem::GetEntryType() const
```

AST · строки 78–78

```
78 Возвращает UE::MediaViewer::EMediaViewerLibraryEntryType::Item
```

<a id="sym-461164"></a>

## FMediaViewerLibraryItem::GetClassColor

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Library/MediaViewerLibraryItem.h, строка 82 · prototype

```
FSlateColor FMediaViewerLibraryItem::GetClassColor(UClass * InClass)
```

[Разбор связанной реализации](symbols-0461.md#sym-460176)

<a id="sym-461165"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaViewer/Source/MediaViewer/Public/MediaViewer.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaViewer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-461166"></a>

## UE::MediaViewer::FMediaViewerArgs::operator ==

Plugins/Media/MediaViewer/Source/MediaViewer/Public/MediaViewer.h, строка 42 · function

```
bool UE::MediaViewer::FMediaViewerArgs::operator ==(const FMediaViewerArgs & InOther) const
```

AST · строки 42–48

```
44 Возвращает bShowToolbar == InOther.bShowToolbar && bShowSidebar == InOther.bShowSidebar && bShowImageViewerStatusBar == InOther.bShowImageViewerStatusBar && bAllowABComparison == InOther.bAllowABComparison
```

<a id="sym-461167"></a>

## UE::MediaViewer::FMediaViewerDelegates::DECLARE_DELEGATE_RetVal

Plugins/Media/MediaViewer/Source/MediaViewer/Public/MediaViewerDelegates.h, строка 33 · prototype

```
UE::MediaViewer::FMediaViewerDelegates::DECLARE_DELEGATE_RetVal(FVector2D,FGetLocation)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector2D,FGetLocation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-461168"></a>

## UE::MediaViewer::IMediaViewerLibraryWidget::ToWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/IMediaViewerLibraryWidget.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::MediaViewer::IMediaViewerLibraryWidget::ToWidget()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461169"></a>

## UE::MediaViewer::IMediaViewerLibraryWidget::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/IMediaViewerLibraryWidget.h, строка 62 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::IMediaViewerLibraryWidget::GetLibrary() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461170"></a>

## UE::MediaViewer::FMediaImageStatusBarExtension::DECLARE_DELEGATE_OneParam

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/MediaImageStatusBarExtender.h, строка 25 · prototype

```
UE::MediaViewer::FMediaImageStatusBarExtension::DECLARE_DELEGATE_OneParam(FDelegate,const TSharedRef<SHorizontalBox> &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FDelegate,const TSharedRef<SHorizontalBox> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-461171"></a>

## UE::MediaViewer::FMediaImageStatusBarExtender::AddExtension

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/MediaImageStatusBarExtender.h, строка 43 · prototype

```
void UE::MediaViewer::FMediaImageStatusBarExtender::AddExtension(FName InExtensionHook,EExtensionHook::Position InHookPosition,const TSharedPtr<FUICommandList> & InCommands,const FMediaImageStatusBarExtension::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0461.md#sym-460351)

Комментарий исходника

```
Adds an extension to the status bar.
@param ExtensionHook The section the extension is applied to.
@param HookPosition Where in relation to the section the extension is applied to.
@param Commands The UI command list responsible for handling actions used in the widgets added in the extension.
@param Delegate Delegate called for adding the extension widgets when the status bar is constructed.
```

<a id="sym-461172"></a>

## UE::MediaViewer::FMediaImageStatusBarExtender::Apply

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/MediaImageStatusBarExtender.h, строка 47 · prototype

```
void UE::MediaViewer::FMediaImageStatusBarExtender::Apply(FName InExtensionHook,EExtensionHook::Position InHookPosition,const TSharedRef<SHorizontalBox> & InHorizontalBox) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460352)

Комментарий исходника

```
Used by the viewport to add extensions to the status bar.
```

<a id="sym-461173"></a>

## UE::MediaViewer::SMediaViewerTab::SLATE_DECLARE_WIDGET

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 23 · function

```
UE::MediaViewer::SMediaViewerTab::SLATE_DECLARE_WIDGET(SMediaViewerTab,SCompoundWidget)
```

Границы Ctags · строки 23–26

```
26 Пустое тело функции.
```

<a id="sym-461174"></a>

## UE::MediaViewer::SMediaViewerTab::SMediaViewerTab

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 33 · prototype

```
UE::MediaViewer::SMediaViewerTab::SMediaViewerTab()
```

[Разбор связанной реализации](symbols-0461.md#sym-460978)

<a id="sym-461175"></a>

## UE::MediaViewer::SMediaViewerTab::Construct

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 37 · prototype

```
void UE::MediaViewer::SMediaViewerTab::Construct(const FArguments & InArgs,const FMediaViewerArgs & InMediaViewerArgs)
```

[Разбор связанной реализации](symbols-0461.md#sym-460981)

<a id="sym-461176"></a>

## UE::MediaViewer::SMediaViewerTab::GetArgs

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 39 · prototype

```
const FMediaViewerArgs & UE::MediaViewer::SMediaViewerTab::GetArgs() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460982)

<a id="sym-461177"></a>

## UE::MediaViewer::SMediaViewerTab::GetLibrary

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 41 · prototype

```
TSharedRef<IMediaViewerLibrary> UE::MediaViewer::SMediaViewerTab::GetLibrary() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460983)

<a id="sym-461178"></a>

## UE::MediaViewer::SMediaViewerTab::GetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 43 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::SMediaViewerTab::GetImageViewer(EMediaImageViewerPosition InPosition) const
```

[Разбор связанной реализации](symbols-0461.md#sym-460984)

<a id="sym-461179"></a>

## UE::MediaViewer::SMediaViewerTab::SetImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 45 · prototype

```
void UE::MediaViewer::SMediaViewerTab::SetImageViewer(EMediaImageViewerPosition InPosition,TSharedPtr<FMediaImageViewer> InImageViewer)
```

[Разбор связанной реализации](symbols-0461.md#sym-460985)

<a id="sym-461180"></a>

## UE::MediaViewer::SMediaViewerTab::GetViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Public/Widgets/SMediaViewerTab.h, строка 47 · prototype

```
TSharedRef<Private::SMediaViewer> UE::MediaViewer::SMediaViewerTab::GetViewer() const
```

[Разбор связанной реализации](symbols-0461.md#sym-460986)

<a id="sym-461181"></a>

## IMfMediaSourceReaderSink::ReceiveSourceReaderEvent

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/IMfMediaSourceReaderSink.h, строка 32 · prototype

```
void IMfMediaSourceReaderSink::ReceiveSourceReaderEvent(MediaEventType Event)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461182"></a>

## IMfMediaSourceReaderSink::ReceiveSourceReaderFlush

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/IMfMediaSourceReaderSink.h, строка 40 · prototype

```
void IMfMediaSourceReaderSink::ReceiveSourceReaderFlush()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461183"></a>

## IMfMediaSourceReaderSink::ReceiveSourceReaderSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/IMfMediaSourceReaderSink.h, строка 53 · prototype

```
void IMfMediaSourceReaderSink::ReceiveSourceReaderSample(IMFSample * Sample,HRESULT Status,DWORD StreamFlags,DWORD StreamIndex,FTimespan Time)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461184"></a>

## FMfMediaByteStream::FMfMediaByteStream

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 22 · function

```
FMfMediaByteStream::FMfMediaByteStream(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

AST · строки 22–26

```
23 Инициализирует — : AsyncReadInProgress(false) , Archive(InArchive) , RefCount(0)
26 Пустое тело функции.
```

<a id="sym-461185"></a>

## STDMETHODIMP_

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 32 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-461186"></a>

## FMfMediaByteStream::GetParameters

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 38 · function

```
STDMETHODIMP FMfMediaByteStream::GetParameters(unsigned long *,unsigned long *)
```

AST · строки 38–41

```
40 Возвращает E_NOTIMPL
```

<a id="sym-461187"></a>

## FMfMediaByteStream::Invoke

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 44 · function

```
STDMETHODIMP FMfMediaByteStream::Invoke(IMFAsyncResult * AsyncResult)
```

AST · строки 44–99

```
47 Объявляет — IUnknown* State = NULL;
49 Если (FAILED(AsyncResult->GetState(&State)))
51   Возвращает S_OK
54 Объявляет — IMFAsyncResult* CallerResult = NULL;
56 Если (FAILED(State->QueryInterface(IID_PPV_ARGS(&CallerResult))))
58   Возвращает S_OK
61 Объявляет — IUnknown* Unknown = NULL;
63 Если ((CallerResult != NULL) && (FAILED(CallerResult->GetObject(&Unknown))))
65   Возвращает S_OK
68 Объявляет — FMfMediaReadState* ReadState = static_cast<FMfMediaReadState*>(Unknown);
71 Объявляет — ULONG cbRead;
72 Вызывает Read(ReadState->GetReadBuffer(), ReadState->GetReadBufferSize() - ReadState->GetBytesRead(), &cbRead)
73 Вызывает ReadState->AddBytesRead(cbRead)
76 Если (CallerResult != NULL)
78   Вызывает CallerResult->SetStatus(S_OK)
79   Вызывает ::MFInvokeCallback(CallerResult)
83 Если (CallerResult != NULL)
85   Вызывает CallerResult->Release()
88 Если (Unknown != NULL)
90   Вызывает Unknown->Release()
93 Если (State != NULL)
95   Вызывает State->Release()
98 Возвращает S_OK
```

<a id="sym-461188"></a>

## FMfMediaByteStream::QueryInterface

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 102 · function

```
STDMETHODIMP FMfMediaByteStream::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 102–120

```
104 Если (Object == NULL)
106   Возвращает E_INVALIDARG
109 Если ((RefID == IID_IUnknown) || (RefID == IID_IMFAsyncCallback) || (RefID == IID_IMFByteStream))
111   Записывает в *Object значение (LPVOID)this
112   Вызывает AddRef()
114   Возвращает NOERROR
117 Записывает в *Object значение NULL
119 Возвращает E_NOINTERFACE
```

<a id="sym-461189"></a>

## STDMETHODIMP_

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 123 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 123–133

```
125 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
127 Если (CurrentRefCount == 0)
129   Операция — delete this
132 Возвращает CurrentRefCount
```

<a id="sym-461190"></a>

## FMfMediaByteStream::BeginRead

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 139 · function

```
STDMETHODIMP FMfMediaByteStream::BeginRead(BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

AST · строки 139–168

```
141 Если ((pCallback == NULL) || (pb == NULL))
143   Возвращает E_INVALIDARG
146 Объявляет — TComPtr<FMfMediaReadState> ReadState = new(std::nothrow) FMfMediaReadState(pb, cb);
148 Если (ReadState == NULL)
150   Возвращает E_OUTOFMEMORY
153 Объявляет — IMFAsyncResult* AsyncResult = NULL;
154 Объявляет — HRESULT Result = ::MFCreateAsyncResult(ReadState, pCallback, punkState, &AsyncResult);
156 Если (SUCCEEDED(Result))
158   Записывает в AsyncReadInProgress значение true
159   Ветка препроцессора — #if PLATFORM_WINDOWS
160     Записывает в Result значение ::MFPutWorkItem(MFASYNC_CALLBACK_QUEUE_STANDARD, this, AsyncResult)
161     Ветка препроцессора — #else
162       Записывает в Result значение ::MFPutWorkItem2(MFASYNC_CALLBACK_QUEUE_STANDARD, 0, this, AsyncResult)
164   Вызывает AsyncResult->Release()
167 Возвращает Result
```

<a id="sym-461191"></a>

## FMfMediaByteStream::BeginWrite

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 171 · function

```
STDMETHODIMP FMfMediaByteStream::BeginWrite(const BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

AST · строки 171–174

```
173 Возвращает E_NOTIMPL
```

<a id="sym-461192"></a>

## FMfMediaByteStream::Close

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 177 · function

```
STDMETHODIMP FMfMediaByteStream::Close()
```

AST · строки 177–180

```
179 Возвращает S_OK
```

<a id="sym-461193"></a>

## FMfMediaByteStream::EndRead

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 183 · function

```
STDMETHODIMP FMfMediaByteStream::EndRead(IMFAsyncResult * pResult,ULONG * pcbRead)
```

AST · строки 183–202

```
185 Если (pcbRead == NULL)
187   Возвращает E_INVALIDARG
190 Объявляет — IUnknown* Unknown;
192 Вызывает pResult->GetObject(&Unknown)
193 Объявляет — FMfMediaReadState* ReadState = static_cast<FMfMediaReadState*>(Unknown);
194 Записывает в *pcbRead значение (ULONG)ReadState->GetBytesRead()
196 Вызывает Unknown->Release()
199 Записывает в AsyncReadInProgress значение false
201 Возвращает S_OK
```

<a id="sym-461194"></a>

## FMfMediaByteStream::EndWrite

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 205 · function

```
STDMETHODIMP FMfMediaByteStream::EndWrite(IMFAsyncResult * pResult,ULONG * pcbWritten)
```

AST · строки 205–208

```
207 Возвращает E_NOTIMPL
```

<a id="sym-461195"></a>

## FMfMediaByteStream::Flush

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 211 · function

```
STDMETHODIMP FMfMediaByteStream::Flush()
```

AST · строки 211–214

```
213 Возвращает E_NOTIMPL
```

<a id="sym-461196"></a>

## FMfMediaByteStream::GetCapabilities

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 217 · function

```
STDMETHODIMP FMfMediaByteStream::GetCapabilities(DWORD * pdwCapabilities)
```

AST · строки 217–223

```
219 Объявляет — FScopeLock ScopeLock(&CriticalSection);
220 Записывает в *pdwCapabilities значение MFBYTESTREAM_IS_READABLE | MFBYTESTREAM_IS_SEEKABLE
222 Возвращает S_OK
```

<a id="sym-461197"></a>

## FMfMediaByteStream::GetCurrentPosition

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 226 · function

```
STDMETHODIMP FMfMediaByteStream::GetCurrentPosition(QWORD * pqwPosition)
```

AST · строки 226–232

```
228 Объявляет — FScopeLock ScopeLock(&CriticalSection);
229 Записывает в *pqwPosition значение Archive->Tell()
231 Возвращает S_OK
```

<a id="sym-461198"></a>

## FMfMediaByteStream::GetLength

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 235 · function

```
STDMETHODIMP FMfMediaByteStream::GetLength(QWORD * pqwLength)
```

AST · строки 235–241

```
237 Объявляет — FScopeLock ScopeLock(&CriticalSection);
238 Записывает в *pqwLength значение (QWORD)Archive->TotalSize()
240 Возвращает S_OK
```

<a id="sym-461199"></a>

## FMfMediaByteStream::IsEndOfStream

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 244 · function

```
STDMETHODIMP FMfMediaByteStream::IsEndOfStream(BOOL * pfEndOfStream)
```

AST · строки 244–255

```
246 Если (pfEndOfStream == NULL)
248   Возвращает E_INVALIDARG
251 Объявляет — FScopeLock ScopeLock(&CriticalSection);
252 Записывает в *pfEndOfStream значение Archive->AtEnd() ? TRUE : FALSE
254 Возвращает S_OK
```

<a id="sym-461200"></a>

## FMfMediaByteStream::Read

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 258 · function

```
STDMETHODIMP FMfMediaByteStream::Read(BYTE * pb,ULONG cb,ULONG * pcbRead)
```

AST · строки 258–289

```
260 Объявляет — FScopeLock ScopeLock(&CriticalSection);
262 Объявляет — int64 Position = Archive->Tell();
263 Объявляет — int64 Size = Archive->TotalSize();
264 Объявляет — ULONG BytesToRead = cb;
266 Если (BytesToRead > (ULONG)Size)
268   Записывает в BytesToRead значение Size
271 Если ((Size - BytesToRead) < Archive->Tell())
273   Записывает в BytesToRead значение Size - Position
276 Если (BytesToRead > 0)
278   Вызывает Archive->Serialize(pb, BytesToRead)
281 Если (pcbRead != NULL)
283   Записывает в *pcbRead значение BytesToRead
286 Вызывает Archive->Seek(Position + BytesToRead)
288 Возвращает S_OK
```

<a id="sym-461201"></a>

## FMfMediaByteStream::Seek

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 292 · function

```
STDMETHODIMP FMfMediaByteStream::Seek(MFBYTESTREAM_SEEK_ORIGIN SeekOrigin,LONGLONG qwSeekOffset,DWORD dwSeekFlags,QWORD * pqwCurrentPosition)
```

AST · строки 292–316

```
294 Объявляет — FScopeLock ScopeLock(&CriticalSection);
296 Если (AsyncReadInProgress)
298   Возвращает S_FALSE
301 Если (SeekOrigin == msoCurrent)
303   Вызывает Archive->Seek(Archive->Tell() + qwSeekOffset)
305 Иначе
307   Вызывает Archive->Seek(qwSeekOffset)
310 Если (pqwCurrentPosition != NULL)
312   Записывает в *pqwCurrentPosition значение (QWORD)Archive->Tell()
315 Возвращает S_OK
```

<a id="sym-461202"></a>

## FMfMediaByteStream::SetLength

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 319 · function

```
STDMETHODIMP FMfMediaByteStream::SetLength(QWORD qwLength)
```

AST · строки 319–322

```
321 Возвращает E_NOTIMPL
```

<a id="sym-461203"></a>

## FMfMediaByteStream::SetCurrentPosition

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 325 · function

```
STDMETHODIMP FMfMediaByteStream::SetCurrentPosition(QWORD qwPosition)
```

AST · строки 325–343

```
327 Объявляет — FScopeLock ScopeLock(&CriticalSection);
329 Если (AsyncReadInProgress)
331   Возвращает S_FALSE
334 Если (qwPosition > (QWORD)Archive->TotalSize())
337   Записывает в qwPosition значение (QWORD)Archive->TotalSize()
340 Вызывает Archive->Seek((int64)qwPosition)
342 Возвращает S_OK
```

<a id="sym-461204"></a>

## FMfMediaByteStream::Write

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.cpp, строка 346 · function

```
STDMETHODIMP FMfMediaByteStream::Write(const BYTE * pb,ULONG cb,ULONG * pcbWritten)
```

AST · строки 346–349

```
348 Возвращает E_NOTIMPL
```

<a id="sym-461205"></a>

## FMfMediaByteStream::FMfMediaByteStream

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 33 · prototype

```
FMfMediaByteStream::FMfMediaByteStream(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

[Разбор связанной реализации](symbols-0462.md#sym-461184)

Комментарий исходника

```
Creates and initializes a new instance from the specified buffer.

@param InArchive The archive to stream from.
```

<a id="sym-461206"></a>

## FMfMediaByteStream::AddRef

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 39 · prototype

```
ULONG FMfMediaByteStream::AddRef()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 112](symbols-0462.md#sym-461188)

<a id="sym-461207"></a>

## FMfMediaByteStream::GetParameters

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 40 · prototype

```
STDMETHODIMP FMfMediaByteStream::GetParameters(unsigned long *,unsigned long *)
```

[Разбор связанной реализации](symbols-0462.md#sym-461186)

<a id="sym-461208"></a>

## FMfMediaByteStream::Invoke

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 41 · prototype

```
STDMETHODIMP FMfMediaByteStream::Invoke(IMFAsyncResult * AsyncResult)
```

[Разбор связанной реализации](symbols-0462.md#sym-461187)

<a id="sym-461209"></a>

## FMfMediaByteStream::QueryInterface

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 42 · prototype

```
STDMETHODIMP FMfMediaByteStream::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0462.md#sym-461188)

<a id="sym-461210"></a>

## FMfMediaByteStream::Release

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 43 · prototype

```
ULONG FMfMediaByteStream::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-461211"></a>

## FMfMediaByteStream::BeginRead

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 49 · prototype

```
STDMETHODIMP FMfMediaByteStream::BeginRead(BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

[Разбор связанной реализации](symbols-0462.md#sym-461190)

<a id="sym-461212"></a>

## FMfMediaByteStream::BeginWrite

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 50 · prototype

```
STDMETHODIMP FMfMediaByteStream::BeginWrite(const BYTE * pb,ULONG cb,IMFAsyncCallback * pCallback,IUnknown * punkState)
```

[Разбор связанной реализации](symbols-0462.md#sym-461191)

<a id="sym-461213"></a>

## FMfMediaByteStream::Close

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 51 · prototype

```
STDMETHODIMP FMfMediaByteStream::Close()
```

[Разбор связанной реализации](symbols-0462.md#sym-461192)

<a id="sym-461214"></a>

## FMfMediaByteStream::EndRead

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 52 · prototype

```
STDMETHODIMP FMfMediaByteStream::EndRead(IMFAsyncResult * pResult,ULONG * pcbRead)
```

[Разбор связанной реализации](symbols-0462.md#sym-461193)

<a id="sym-461215"></a>

## FMfMediaByteStream::EndWrite

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 53 · prototype

```
STDMETHODIMP FMfMediaByteStream::EndWrite(IMFAsyncResult * pResult,ULONG * pcbWritten)
```

[Разбор связанной реализации](symbols-0462.md#sym-461194)

<a id="sym-461216"></a>

## FMfMediaByteStream::Flush

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 54 · prototype

```
STDMETHODIMP FMfMediaByteStream::Flush()
```

[Разбор связанной реализации](symbols-0462.md#sym-461195)

<a id="sym-461217"></a>

## FMfMediaByteStream::GetCapabilities

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 55 · prototype

```
STDMETHODIMP FMfMediaByteStream::GetCapabilities(DWORD * pdwCapabilities)
```

[Разбор связанной реализации](symbols-0462.md#sym-461196)

<a id="sym-461218"></a>

## FMfMediaByteStream::GetCurrentPosition

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 56 · prototype

```
STDMETHODIMP FMfMediaByteStream::GetCurrentPosition(QWORD * pqwPosition)
```

[Разбор связанной реализации](symbols-0462.md#sym-461197)

<a id="sym-461219"></a>

## FMfMediaByteStream::GetLength

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 57 · prototype

```
STDMETHODIMP FMfMediaByteStream::GetLength(QWORD * pqwLength)
```

[Разбор связанной реализации](symbols-0462.md#sym-461198)

<a id="sym-461220"></a>

## FMfMediaByteStream::IsEndOfStream

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 58 · prototype

```
STDMETHODIMP FMfMediaByteStream::IsEndOfStream(BOOL * pfEndOfStream)
```

[Разбор связанной реализации](symbols-0462.md#sym-461199)

<a id="sym-461221"></a>

## FMfMediaByteStream::Read

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 59 · prototype

```
STDMETHODIMP FMfMediaByteStream::Read(BYTE * pb,ULONG cb,ULONG * pcbRead)
```

[Разбор связанной реализации](symbols-0462.md#sym-461200)

<a id="sym-461222"></a>

## FMfMediaByteStream::Seek

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 60 · prototype

```
STDMETHODIMP FMfMediaByteStream::Seek(MFBYTESTREAM_SEEK_ORIGIN SeekOrigin,LONGLONG qwSeekOffset,DWORD dwSeekFlags,QWORD * pqwCurrentPosition)
```

[Разбор связанной реализации](symbols-0462.md#sym-461201)

<a id="sym-461223"></a>

## FMfMediaByteStream::SetLength

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 61 · prototype

```
STDMETHODIMP FMfMediaByteStream::SetLength(QWORD qwLength)
```

[Разбор связанной реализации](symbols-0462.md#sym-461202)

<a id="sym-461224"></a>

## FMfMediaByteStream::SetCurrentPosition

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 62 · prototype

```
STDMETHODIMP FMfMediaByteStream::SetCurrentPosition(QWORD qwPosition)
```

[Разбор связанной реализации](symbols-0462.md#sym-461203)

<a id="sym-461225"></a>

## FMfMediaByteStream::Write

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 63 · prototype

```
STDMETHODIMP FMfMediaByteStream::Write(const BYTE * pb,ULONG cb,ULONG * pcbWritten)
```

[Разбор связанной реализации](symbols-0462.md#sym-461204)

<a id="sym-461226"></a>

## FMfMediaByteStream::~FMfMediaByteStream

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 68 · prototype

```
FMfMediaByteStream::~FMfMediaByteStream()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461227"></a>

## FMfMediaByteStream::OpenArchive

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 80 · prototype

```
bool FMfMediaByteStream::OpenArchive(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl)
```

Комментарий исходника

```
Open media source from a byte stream.

@param Archive The archive holding the media data.
@param OriginalUrl The original URL of the media that was loaded into the buffer.
@return true if the media was opened, false otherwise.
@see OpenUrl
```

<a id="sym-461228"></a>

## FMfMediaByteStream::OpenUrl

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaByteStream.h, строка 89 · prototype

```
bool FMfMediaByteStream::OpenUrl(const FString & Url)
```

Комментарий исходника

```
Open media source from a file or internet URL.

@param Url The URL of the media to open (file name or web address).
@return true if the media was opened, false otherwise.
@see OpenArchive
```

<a id="sym-461229"></a>

## FMfMediaReadState::FMfMediaReadState

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 32 · function

```
FMfMediaReadState::FMfMediaReadState(BYTE * InReadBuffer,ULONG InReadBufferSize)
```

AST · строки 32–37

```
33 Инициализирует — : BytesRead(0) , ReadBuffer(InReadBuffer) , ReadBufferSize(InReadBufferSize) , RefCount(0)
37 Пустое тело функции.
```

<a id="sym-461230"></a>

## FMfMediaReadState::AddBytesRead

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 46 · function

```
void FMfMediaReadState::AddBytesRead(uint64 BytesToAdd)
```

AST · строки 46–49

```
48 Обновляет BytesRead операцией += с BytesToAdd
```

<a id="sym-461231"></a>

## FMfMediaReadState::GetReadBuffer

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 56 · function

```
BYTE * FMfMediaReadState::GetReadBuffer() const
```

AST · строки 56–59

```
58 Возвращает ReadBuffer
```

<a id="sym-461232"></a>

## FMfMediaReadState::GetReadBufferSize

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 66 · function

```
ULONG FMfMediaReadState::GetReadBufferSize() const
```

AST · строки 66–69

```
68 Возвращает ReadBufferSize
```

<a id="sym-461233"></a>

## FMfMediaReadState::GetBytesRead

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 76 · function

```
uint64 FMfMediaReadState::GetBytesRead() const
```

AST · строки 76–79

```
78 Возвращает BytesRead
```

<a id="sym-461234"></a>

## FMfMediaReadState::QueryInterface

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 85 · function

```
STDMETHODIMP FMfMediaReadState::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 85–103

```
87 Если (Object == NULL)
89   Возвращает E_INVALIDARG
92 Если (RefID == IID_IUnknown)
94   Записывает в *Object значение (LPVOID)this
95   Вызывает AddRef()
97   Возвращает NOERROR
100 Записывает в *Object значение NULL
102 Возвращает E_NOINTERFACE
```

<a id="sym-461235"></a>

## FMfMediaReadState::AddRef

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 105 · function

```
ULONG FMfMediaReadState::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-461236"></a>

## FMfMediaReadState::Release

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 110 · function

```
ULONG FMfMediaReadState::Release()
```

AST · строки 110–120

```
112 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
114 Если (CurrentRefCount == 0)
116   Операция — delete this
119 Возвращает CurrentRefCount
```

<a id="sym-461237"></a>

## FMfMediaReadState::~FMfMediaReadState

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaReadState.h, строка 125 · prototype

```
FMfMediaReadState::~FMfMediaReadState()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461238"></a>

## FMfMediaSourceReaderCallback::FMfMediaSourceReaderCallback

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 23 · function

```
FMfMediaSourceReaderCallback::FMfMediaSourceReaderCallback(IMfMediaSourceReaderSink & InSink)
```

AST · строки 23–26

```
24 Инициализирует — : RefCount(0) , Sink(InSink)
26 Пустое тело функции.
```

<a id="sym-461239"></a>

## FMfMediaSourceReaderCallback::~FMfMediaSourceReaderCallback

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 29 · function

```
FMfMediaSourceReaderCallback::~FMfMediaSourceReaderCallback()
```

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Callback %p: Destroyed)", this)
```

<a id="sym-461240"></a>

## FMfMediaSourceReaderCallback::OnEvent

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 38 · function

```
STDMETHODIMP FMfMediaSourceReaderCallback::OnEvent(DWORD,IMFMediaEvent * Event)
```

AST · строки 38–69

```
41 Объявляет — MediaEventType EventType = MEUnknown;
43 Объявляет — const HRESULT Result = Event->GetType(&EventType);
45 Если (FAILED(Result))
47   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Callback %p: Failed to get session event type: %ls", this, *MfMedia::ResultToString(Result))
48   Возвращает Result
53 Объявляет — HRESULT EventStatus = S_FALSE;
55 Объявляет — const HRESULT Result = Event->GetStatus(&EventStatus);
57 Если (FAILED(Result))
59   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Callback %p: Failed to get event status: %ls", this, *MfMedia::ResultToString(Result))
60   Возвращает Result
64 Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Callback %p: Event [%ls]: %ls", this, *MfMedia::MediaEventToString(EventType), *MfMedia::ResultToString(EventStatus))
66 Вызывает Sink.ReceiveSourceReaderEvent(EventType)
68 Возвращает S_OK
```

<a id="sym-461241"></a>

## FMfMediaSourceReaderCallback::OnFlush

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 72 · function

```
STDMETHODIMP FMfMediaSourceReaderCallback::OnFlush(DWORD)
```

AST · строки 72–77

```
74 Вызывает Sink.ReceiveSourceReaderFlush()
76 Возвращает S_OK
```

<a id="sym-461242"></a>

## FMfMediaSourceReaderCallback::OnReadSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 80 · function

```
STDMETHODIMP FMfMediaSourceReaderCallback::OnReadSample(HRESULT Status,DWORD StreamIndex,DWORD StreamFlags,LONGLONG Timestamp,IMFSample * Sample)
```

AST · строки 80–89

```
82 Ветка препроцессора — #if MFMEDIASOURCEREADERCALLBACK_TRACE_SAMPLES
83   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Callback %p: Sample read: %ls (stream = %i, status = %i, flags = %i)", this, *FTimespan(Timestamp).ToString(), StreamIndex, Status, StreamFlags)
86 Вызывает Sink.ReceiveSourceReaderSample(Sample, Status, StreamFlags, StreamIndex, FTimespan(Timestamp))
88 Возвращает S_OK
```

<a id="sym-461243"></a>

## STDMETHODIMP_

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 95 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–98

```
97 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-461244"></a>

## FMfMediaSourceReaderCallback::QueryInterface

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 106 · function

```
STDMETHODIMP FMfMediaSourceReaderCallback::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 106–124

```
108 Если (Object == NULL)
110   Возвращает E_INVALIDARG
113 Если ((RefID == IID_IUnknown) || (RefID == IID_IMFSourceReaderCallback))
115   Записывает в *Object значение (LPVOID)this
116   Вызывает AddRef()
118   Возвращает NOERROR
121 Записывает в *Object значение NULL
123 Возвращает E_NOINTERFACE
```

<a id="sym-461245"></a>

## STDMETHODIMP_

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.cpp, строка 131 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 131–141

```
133 Объявляет — int32 CurrentRefCount = FPlatformAtomics::InterlockedDecrement(&RefCount);
135 Если (CurrentRefCount == 0)
137   Операция — delete this
140 Возвращает CurrentRefCount
```

<a id="sym-461246"></a>

## FMfMediaSourceReaderCallback::FMfMediaSourceReaderCallback

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 32 · prototype

```
FMfMediaSourceReaderCallback::FMfMediaSourceReaderCallback(IMfMediaSourceReaderSink & InSink)
```

[Разбор связанной реализации](symbols-0462.md#sym-461238)

Комментарий исходника

```
Create and initialize a new instance.

@param InSink The object that receives the callbacks.
```

<a id="sym-461247"></a>

## FMfMediaSourceReaderCallback::OnEvent

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 38 · prototype

```
STDMETHODIMP FMfMediaSourceReaderCallback::OnEvent(DWORD,IMFMediaEvent * Event)
```

[Разбор связанной реализации](symbols-0462.md#sym-461240)

<a id="sym-461248"></a>

## FMfMediaSourceReaderCallback::OnFlush

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 39 · prototype

```
STDMETHODIMP FMfMediaSourceReaderCallback::OnFlush(DWORD)
```

[Разбор связанной реализации](symbols-0462.md#sym-461241)

<a id="sym-461249"></a>

## FMfMediaSourceReaderCallback::OnReadSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 40 · prototype

```
STDMETHODIMP FMfMediaSourceReaderCallback::OnReadSample(HRESULT Status,DWORD StreamIndex,DWORD StreamFlags,LONGLONG Timestamp,IMFSample * Sample)
```

[Разбор связанной реализации](symbols-0462.md#sym-461242)

<a id="sym-461250"></a>

## FMfMediaSourceReaderCallback::AddRef

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 46 · prototype

```
ULONG FMfMediaSourceReaderCallback::AddRef()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 116](symbols-0462.md#sym-461244)

<a id="sym-461251"></a>

## FMfMediaSourceReaderCallback::QueryInterface

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 47 · prototype

```
STDMETHODIMP FMfMediaSourceReaderCallback::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0462.md#sym-461244)

<a id="sym-461252"></a>

## FMfMediaSourceReaderCallback::Release

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 48 · prototype

```
ULONG FMfMediaSourceReaderCallback::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-461253"></a>

## FMfMediaSourceReaderCallback::~FMfMediaSourceReaderCallback

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaSourceReaderCallback.h, строка 53 · prototype

```
FMfMediaSourceReaderCallback::~FMfMediaSourceReaderCallback()
```

[Разбор связанной реализации](symbols-0462.md#sym-461239)

Комментарий исходника

```
Hidden destructor (life time is managed by COM).
```

<a id="sym-461254"></a>

## MfMedia::CreateOutputType

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 35 · function

```
TComPtr<IMFMediaType> MfMedia::CreateOutputType(const GUID & MajorType,const GUID & SubType,bool AllowNonStandardCodecs)
```

AST · строки 35–224

```
37 Объявляет — TComPtr<IMFMediaType> OutputType;
39 Объявляет — HRESULT Result = ::MFCreateMediaType(&OutputType);
41 Если (FAILED(Result))
43   Вызывает UE_LOGF(LogMfMedia, Warning, "Failed to create %ls output type: %ls", *MajorTypeToString(MajorType), *ResultToString(Result))
44   Возвращает NULL
47 Записывает в Result значение OutputType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)
49 Если (FAILED(Result))
51   Вызывает UE_LOGF(LogMfMedia, Warning, "Failed to initialize %ls output type: %ls", *MajorTypeToString(MajorType), *ResultToString(Result))
52   Возвращает NULL
56 Если (MajorType == MFMediaType_Audio)
59   Ветка препроцессора — #if MFMEDIA_PLATFORM_SUPPORTS_ONLY_AAC
60     Если (SubType != MFAudioFormat_AAC)
62       Вызывает UE_LOGF(LogMfMedia, Warning, "Skipping unsupported audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
63       Возвращает NULL
65     Ветка препроцессора — #else
66       Если (FMemory::Memcmp(&SubType.Data2, &MFMPEG4Format_Base.Data2, 12) == 0)
68         Если (AllowNonStandardCodecs)
70           Вызывает UE_LOGF(LogMfMedia, Verbose, "Allowing non-standard MP4 audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
72         Иначе
74           Объявляет — const bool DocumentedFormat = (SubType.Data1 == WAVE_FORMAT_ADPCM) || (SubType.Data1 == WAVE_FORMAT_ALAW) || (SubType.Data1 == WAVE_FORMAT_MULAW) || (SubType.Data1 == WAVE_FORMAT_IMA_ADPCM) || (SubType.Data1 == MFAudioFormat_AAC.Data1) || (SubType.Data1 == MFAudioFormat_MP3.Data1) || (SubType.Data1 == MFAudioFormat_PCM.Data1);
83           Объявляет — const bool UndocumentedFormat = (SubType.Data1 == WAVE_FORMAT_WMAUDIO2) || (SubType.Data1 == WAVE_FORMAT_WMAUDIO3) || (SubType.Data1 == WAVE_FORMAT_WMAUDIO_LOSSLESS);
88           Если (!DocumentedFormat && !UndocumentedFormat)
90             Вызывает UE_LOGF(LogMfMedia, Warning, "Skipping non-standard MP4 audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
91             Возвращает NULL
95       Иначе
95         Если (FMemory::Memcmp(&SubType.Data2, &MFAudioFormat_Base.Data2, 12) != 0)
97           Если (AllowNonStandardCodecs)
99             Вызывает UE_LOGF(LogMfMedia, Verbose, "Allowing non-standard audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
101           Иначе
103             Вызывает UE_LOGF(LogMfMedia, Warning, "Skipping non-standard audio type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
104             Возвращает NULL
110   Если (FAILED(OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)) || FAILED(OutputType->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_PCM)) || FAILED(OutputType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16u)))
116     Вызывает UE_LOGF(LogMfMedia, Warning, "Failed to initialize audio output type")
117     Возвращает NULL
120 Иначе
120   Если (MajorType == MFMediaType_SAMI)
123     Объявляет — const HRESULT Result = OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_SAMI);
125     Если (FAILED(Result))
127       Вызывает UE_LOGF(LogMfMedia, Warning, "Failed to initialize caption output type: %ls", *ResultToString(Result))
128       Возвращает NULL
131   Иначе
131     Если (MajorType == MFMediaType_Video)
134       Ветка препроцессора — #if MFMEDIA_PLATFORM_SUPPORTS_ONLY_H264
135         Если ((SubType != MFVideoFormat_H264) && (SubType == MFVideoFormat_H264_ES))
137           Вызывает UE_LOGF(LogMfMedia, Warning, "Unsupported video type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
138           Возвращает NULL
140         Ветка препроцессора — #else
141           Если (FMemory::Memcmp(&SubType.Data2, &MFVideoFormat_Base.Data2, 12) != 0)
143             Если (AllowNonStandardCodecs)
145               Вызывает UE_LOGF(LogMfMedia, Verbose, "Allowing non-standard video type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
147             Иначе
149               Вызывает UE_LOGF(LogMfMedia, Warning, "Skipping non-standard video type %ls (%ls) \"%ls\"", *SubTypeToString(SubType), *GuidToString(SubType), *FourccToString(SubType.Data1))
150               Возвращает NULL
153           Ветка препроцессора — #if PLATFORM_WINDOWS
154             Если ((SubType == MFVideoFormat_H264) || (SubType == MFVideoFormat_H264_ES))
156               Если (!FPlatformMisc::VerifyWindowsVersion(6, 1) /*Win7*/)
158                 Вызывает UE_LOGF(LogMfMedia, Warning, "H264 video type requires Windows 7 or newer (your version is %ls)", *FPlatformMisc::GetOSVersion())
159                 Возвращает NULL
163             Если ((SubType == MFVideoFormat_HEVC) || (SubType == MFVideoFormat_HEVC_ES))
165               Если (!FPlatformMisc::VerifyWindowsVersion(10, 0) /*Win10*/)
167                 Если (!FPlatformMisc::VerifyWindowsVersion(6, 2) /*Win8*/)
169                   Вызывает UE_LOGF(LogMfMedia, Warning, "HEVC video type requires Windows 10 or newer (your version is %ls", *FPlatformMisc::GetOSVersion())
170                   Возвращает NULL
173                 Вызывает UE_LOGF(LogMfMedia, Warning, "HEVC video type requires Windows 10 or newer (your version is %ls), and game must be manifested for Windows 10", *FPlatformMisc::GetOSVersion())
181       Объявляет — HRESULT Result = OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video);
183       Если (FAILED(Result))
185         Вызывает UE_LOGF(LogMfMedia, Warning, "Failed to set video output type: %ls", *ResultToString(Result))
186         Возвращает NULL
189       Ветка препроцессора — #if MFMEDIA_PLATFORM_SUPPORTS_ONLY_NV12
190         Записывает в Result значение OutputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_NV12)
191         Ветка препроцессора — #else
192           Если ((SubType == MFVideoFormat_HEVC) || (SubType == MFVideoFormat_HEVC_ES) || (SubType == MFVideoFormat_NV12) || (SubType == MFVideoFormat_IYUV))
197             Записывает в Result значение OutputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_NV12)
199           Иначе
201             Объявляет — const bool Uncompressed = (SubType == MFVideoFormat_RGB555) || (SubType == MFVideoFormat_RGB565) || (SubType == MFVideoFormat_RGB24) || (SubType == MFVideoFormat_RGB32) || (SubType == MFVideoFormat_ARGB32);
208             Записывает в Result значение OutputType->SetGUID(MF_MT_SUBTYPE, Uncompressed ? MFVideoFormat_RGB32 : MFVideoFormat_YUY2)
212       Если (FAILED(Result))
214         Вызывает UE_LOGF(LogMfMedia, Warning, "Failed to set video output sub-type: %ls", *ResultToString(Result))
215         Возвращает NULL
218     Иначе
220       Возвращает NULL
223 Возвращает OutputType
```

<a id="sym-461255"></a>

## MfMedia::FourccToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 227 · function

```
FString MfMedia::FourccToString(unsigned long Fourcc)
```

AST · строки 227–235

```
229 Возвращает FString::Printf(TEXT("%c%c%c%c"), (Fourcc >> 24) & 0xff, (Fourcc >> 16) & 0xff, (Fourcc >> 8) & 0xff, Fourcc & 0xff )
```

<a id="sym-461256"></a>

## MfMedia::GuidToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 238 · function

```
FString MfMedia::GuidToString(const GUID & Guid)
```

AST · строки 238–247

```
240 Возвращает FString::Printf(TEXT("%08x-%04x-%04x-%08x%08x"), Guid.Data1, Guid.Data2, Guid.Data3, *((unsigned long*)&Guid.Data4[0]), *((unsigned long*)&Guid.Data4[4]) )
```

<a id="sym-461257"></a>

## MfMedia::MajorTypeToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 250 · function

```
FString MfMedia::MajorTypeToString(const GUID & MajorType)
```

AST · строки 250–265

```
252 Если (MajorType == MFMediaType_Default)
252   Возвращает TEXT("Default")
253 Если (MajorType == MFMediaType_Audio)
253   Возвращает TEXT("Audio")
254 Если (MajorType == MFMediaType_Video)
254   Возвращает TEXT("Video")
255 Если (MajorType == MFMediaType_Protected)
255   Возвращает TEXT("Protected")
256 Если (MajorType == MFMediaType_SAMI)
256   Возвращает TEXT("SAMI")
257 Если (MajorType == MFMediaType_Script)
257   Возвращает TEXT("Script")
258 Если (MajorType == MFMediaType_Image)
258   Возвращает TEXT("Image")
259 Если (MajorType == MFMediaType_HTML)
259   Возвращает TEXT("HTML")
260 Если (MajorType == MFMediaType_Binary)
260   Возвращает TEXT("Binary")
261 Если (MajorType == MFMediaType_FileTransfer)
261   Возвращает TEXT("FileTransfer")
262 Если (MajorType == MFMediaType_Stream)
262   Возвращает TEXT("Stream")
264 Возвращает GuidToString(MajorType)
```

<a id="sym-461258"></a>

## MfMedia::MediaEventToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 268 · function

```
FString MfMedia::MediaEventToString(MediaEventType Event)
```

AST · строки 268–383

```
270 Выбор ветви — switch (Event)
272   Ветка MEUnknown
272     Возвращает TEXT("Unknown")
273   Ветка MEError
273     Возвращает TEXT("Error")
274   Ветка MEExtendedType
274     Возвращает TEXT("Extended Type")
275   Ветка MENonFatalError
275     Возвращает TEXT("Non-fatal Error")
276   Ветка MESessionUnknown
276     Возвращает TEXT("Session Unknown")
277   Ветка MESessionTopologySet
277     Возвращает TEXT("Session Topology Set")
278   Ветка MESessionTopologiesCleared
278     Возвращает TEXT("Session Topologies Cleared")
279   Ветка MESessionStarted
279     Возвращает TEXT("Session Started")
280   Ветка MESessionPaused
280     Возвращает TEXT("Session Paused")
281   Ветка MESessionStopped
281     Возвращает TEXT("Session Stopped")
282   Ветка MESessionClosed
282     Возвращает TEXT("Session Closed")
283   Ветка MESessionEnded
283     Возвращает TEXT("Session Ended")
284   Ветка MESessionRateChanged
284     Возвращает TEXT("Session Rate Changed")
285   Ветка MESessionScrubSampleComplete
285     Возвращает TEXT("Session Scrub Sample Complete")
286   Ветка MESessionCapabilitiesChanged
286     Возвращает TEXT("Session Capabilities Changed")
287   Ветка MESessionTopologyStatus
287     Возвращает TEXT("Session Topology Status")
288   Ветка MESessionNotifyPresentationTime
288     Возвращает TEXT("Session Notify Presentation Time")
289   Ветка MENewPresentation
289     Возвращает TEXT("New Presentation")
290   Ветка MELicenseAcquisitionStart
290     Возвращает TEXT("License Acquisition Start")
291   Ветка MELicenseAcquisitionCompleted
291     Возвращает TEXT("License Acquisition Completed")
292   Ветка MEIndividualizationStart
292     Возвращает TEXT("Individualization Start")
293   Ветка MEIndividualizationCompleted
293     Возвращает TEXT("Individualization Completed")
294   Ветка MEEnablerProgress
294     Возвращает TEXT("Enabler Progress")
295   Ветка MEEnablerCompleted
295     Возвращает TEXT("Enabler Completed")
296   Ветка MEPolicyError
296     Возвращает TEXT("Policy Error")
297   Ветка MEPolicyReport
297     Возвращает TEXT("Policy Report")
298   Ветка MEBufferingStarted
298     Возвращает TEXT("Buffering Started")
299   Ветка MEBufferingStopped
299     Возвращает TEXT("Buffering Stopped")
300   Ветка MEConnectStart
300     Возвращает TEXT("Connect Start")
301   Ветка MEConnectEnd
301     Возвращает TEXT("Connect End")
302   Ветка MEReconnectStart
302     Возвращает TEXT("Reconnect Start")
303   Ветка MEReconnectEnd
303     Возвращает TEXT("Reconnect End")
304   Ветка MERendererEvent
304     Возвращает TEXT("Renderer Event")
305   Ветка MESessionStreamSinkFormatChanged
305     Возвращает TEXT("Session Stream Sink Format Changed")
306   Ветка MESourceUnknown
306     Возвращает TEXT("Source Unknown")
307   Ветка MESourceStarted
307     Возвращает TEXT("Source Started")
308   Ветка MEStreamStarted
308     Возвращает TEXT("Stream Started")
309   Ветка MESourceSeeked
309     Возвращает TEXT("Source Seeked")
310   Ветка MEStreamSeeked
310     Возвращает TEXT("Stream Seeked")
311   Ветка MENewStream
311     Возвращает TEXT("New Stream")
312   Ветка MEUpdatedStream
312     Возвращает TEXT("Updated Stream")
313   Ветка MESourceStopped
313     Возвращает TEXT("Source Stopped")
314   Ветка MEStreamStopped
314     Возвращает TEXT("Stream Stopped")
315   Ветка MESourcePaused
315     Возвращает TEXT("Source Paused")
316   Ветка MEStreamPaused
316     Возвращает TEXT("Stream Paused")
317   Ветка MEEndOfPresentation
317     Возвращает TEXT("End of Presentation")
318   Ветка MEEndOfStream
318     Возвращает TEXT("End of Stream")
319   Ветка MEMediaSample
319     Возвращает TEXT("Media Sample")
320   Ветка MEStreamTick
320     Возвращает TEXT("Stream Tick")
321   Ветка MEStreamThinMode
321     Возвращает TEXT("Stream Thin Mode")
322   Ветка MEStreamFormatChanged
322     Возвращает TEXT("Stream Format Changed")
323   Ветка MESourceRateChanged
323     Возвращает TEXT("Source Rate Changed")
324   Ветка MEEndOfPresentationSegment
324     Возвращает TEXT("End of Presentation Segment")
325   Ветка MESourceCharacteristicsChanged
325     Возвращает TEXT("Source Characteristics Changed")
326   Ветка MESourceRateChangeRequested
326     Возвращает TEXT("Source Rate Change Requested")
327   Ветка MESourceMetadataChanged
327     Возвращает TEXT("Source Metadata Changed")
328   Ветка MESequencerSourceTopologyUpdated
328     Возвращает TEXT("Sequencer Source Topology Updated")
329   Ветка MESinkUnknown
329     Возвращает TEXT("Sink Unknown")
330   Ветка MEStreamSinkStarted
330     Возвращает TEXT("Stream Sink Started")
331   Ветка MEStreamSinkStopped
331     Возвращает TEXT("Stream Sink Stopped")
332   Ветка MEStreamSinkPaused
332     Возвращает TEXT("Strema Sink Paused")
333   Ветка MEStreamSinkRateChanged
333     Возвращает TEXT("Stream Sink Rate Changed")
334   Ветка MEStreamSinkRequestSample
334     Возвращает TEXT("Stream Sink Request Sample")
335   Ветка MEStreamSinkMarker
335     Возвращает TEXT("Stream Sink Marker")
336   Ветка MEStreamSinkPrerolled
336     Возвращает TEXT("Stream Sink Prerolled")
337   Ветка MEStreamSinkScrubSampleComplete
337     Возвращает TEXT("Stream Sink Scrub Sample Complete")
338   Ветка MEStreamSinkFormatChanged
338     Возвращает TEXT("Stream Sink Format Changed")
339   Ветка MEStreamSinkDeviceChanged
339     Возвращает TEXT("Stream Sink Device Changed")
340   Ветка MEQualityNotify
340     Возвращает TEXT("Quality Notify")
341   Ветка MESinkInvalidated
341     Возвращает TEXT("Sink Invalidated")
342   Ветка MEAudioSessionNameChanged
342     Возвращает TEXT("Audio Session Name Changed")
343   Ветка MEAudioSessionVolumeChanged
343     Возвращает TEXT("Audio Session Volume Changed")
344   Ветка MEAudioSessionDeviceRemoved
344     Возвращает TEXT("Audio Session Device Removed")
345   Ветка MEAudioSessionServerShutdown
345     Возвращает TEXT("Audio Session Server Shutdown")
346   Ветка MEAudioSessionGroupingParamChanged
346     Возвращает TEXT("Audio Session Grouping Param Changed")
347   Ветка MEAudioSessionIconChanged
347     Возвращает TEXT("Audio Session Icion Changed")
348   Ветка MEAudioSessionFormatChanged
348     Возвращает TEXT("Audio Session Format Changed")
349   Ветка MEAudioSessionDisconnected
349     Возвращает TEXT("Audio Session Disconnected")
350   Ветка MEAudioSessionExclusiveModeOverride
350     Возвращает TEXT("Audio Session Exclusive Mode Override")
351   Ветка MECaptureAudioSessionVolumeChanged
351     Возвращает TEXT("Capture Audio Session Volume Changed")
352   Ветка MECaptureAudioSessionDeviceRemoved
352     Возвращает TEXT("Capture Audio Session Device Removed")
353   Ветка MECaptureAudioSessionFormatChanged
353     Возвращает TEXT("Capture Audio Session Format Changed")
354   Ветка MECaptureAudioSessionDisconnected
354     Возвращает TEXT("Capture Audio Session Disconnected")
355   Ветка MECaptureAudioSessionExclusiveModeOverride
355     Возвращает TEXT("Capture Audio Session Exclusive Mode Override")
356   Ветка MECaptureAudioSessionServerShutdown
356     Возвращает TEXT("Capture Audio Session Server Shutdown")
357   Ветка METrustUnknown
357     Возвращает TEXT("Trust Unknown")
358   Ветка MEPolicyChanged
358     Возвращает TEXT("Policy Changed")
359   Ветка MEContentProtectionMessage
359     Возвращает TEXT("Content Protection Message")
360   Ветка MEPolicySet
360     Возвращает TEXT("Policy Set")
361   Ветка MEWMDRMLicenseBackupCompleted
361     Возвращает TEXT("WM DRM License Backup Completed")
362   Ветка MEWMDRMLicenseBackupProgress
362     Возвращает TEXT("WM DRM License Backup Progress")
363   Ветка MEWMDRMLicenseRestoreCompleted
363     Возвращает TEXT("WM DRM License Restore Completed")
364   Ветка MEWMDRMLicenseRestoreProgress
364     Возвращает TEXT("WM DRM License Restore Progress")
365   Ветка MEWMDRMLicenseAcquisitionCompleted
365     Возвращает TEXT("WM DRM License Acquisition Completed")
366   Ветка MEWMDRMIndividualizationCompleted
366     Возвращает TEXT("WM DRM Individualization Completed")
367   Ветка MEWMDRMIndividualizationProgress
367     Возвращает TEXT("WM DRM Individualization Progress")
368   Ветка MEWMDRMProximityCompleted
368     Возвращает TEXT("WM DRM Proximity Completed")
369   Ветка MEWMDRMLicenseStoreCleaned
369     Возвращает TEXT("WM DRM License Store Cleaned")
370   Ветка MEWMDRMRevocationDownloadCompleted
370     Возвращает TEXT("WM DRM Revocation Download Completed")
371   Ветка METransformUnknown
371     Возвращает TEXT("Transform Unkonwn")
372   Ветка METransformNeedInput
372     Возвращает TEXT("Transform Need Input")
373   Ветка METransformHaveOutput
373     Возвращает TEXT("Transform Have Output")
374   Ветка METransformDrainComplete
374     Возвращает TEXT("Transform Drain Complete")
375   Ветка METransformMarker
375     Возвращает TEXT("Transform Marker")
376   Ветка MEByteStreamCharacteristicsChanged
376     Возвращает TEXT("Byte Stream Characteristics Changed")
377   Ветка MEVideoCaptureDeviceRemoved
377     Возвращает TEXT("Video Capture Device Removed")
378   Ветка MEVideoCaptureDevicePreempted
378     Возвращает TEXT("Video Capture Device Preempted")
380   Ветка default
381     Возвращает FString::Printf(TEXT("Unknown event %i"), Event)
```

<a id="sym-461259"></a>

## MfMedia::ResolveMediaSource

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 386 · function

```
TComPtr<IMFMediaSource> MfMedia::ResolveMediaSource(TSharedPtr<FArchive,ESPMode::ThreadSafe> Archive,const FString & Url,bool Precache)
```

AST · строки 386–477

```
389 Если (!Archive.IsValid() && Url.StartsWith(TEXT("file://")))
391   Объявляет — const TCHAR* FilePath = &Url[7];
393   Если (Precache)
395     Объявляет — FArrayReader* Reader = new FArrayReader;
397     Если (FFileHelper::LoadFileToArray(*Reader, FilePath))
399       Записывает в Archive значение MakeShareable(Reader)
401     Иначе
403       Операция — delete Reader
406   Иначе
408     Записывает в Archive значение MakeShareable(IFileManager::Get().CreateFileReader(FilePath))
411   Если (!Archive.IsValid())
413     Вызывает UE_LOGF(LogMfMedia, Error, "Failed to open or read media file %ls", FilePath)
414     Возвращает NULL
417   Если (Archive->TotalSize() == 0)
419     Вызывает UE_LOGF(LogMfMedia, Error, "Cannot open media from empty file %ls.", FilePath)
420     Возвращает NULL
425 Объявляет — TComPtr<IMFSourceResolver> SourceResolver;
427 Объявляет — const HRESULT Result = ::MFCreateSourceResolver(&SourceResolver);
429 Если (FAILED(Result))
431   Вызывает UE_LOGF(LogMfMedia, Error, "Failed to create media source resolver: %ls", *MfMedia::ResultToString(Result))
432   Возвращает NULL
437 Объявляет — TComPtr<IUnknown> SourceObject;
439 Объявляет — MF_OBJECT_TYPE ObjectType;
441 Если (Archive.IsValid())
443   Объявляет — TComPtr<FMfMediaByteStream> ByteStream = new FMfMediaByteStream(Archive.ToSharedRef());
444   Объявляет — const HRESULT Result = SourceResolver->CreateObjectFromByteStream(ByteStream, *Url, MF_RESOLUTION_MEDIASOURCE, NULL, &ObjectType, &SourceObject);
446   Если (FAILED(Result))
448     Вызывает UE_LOGF(LogMfMedia, Error, "Failed to resolve byte stream %ls: %ls", *Url, *MfMedia::ResultToString(Result))
449     Возвращает NULL
452 Иначе
454   Объявляет — const HRESULT Result = SourceResolver->CreateObjectFromURL(*Url, MF_RESOLUTION_MEDIASOURCE, NULL, &ObjectType, &SourceObject);
456   Если (FAILED(Result))
458     Вызывает UE_LOGF(LogMfMedia, Error, "Failed to resolve URL %ls: %ls", *Url, *MfMedia::ResultToString(Result))
459     Возвращает NULL
465 Объявляет — TComPtr<IMFMediaSource> MediaSource;
467 Объявляет — const HRESULT Result = SourceObject->QueryInterface(IID_PPV_ARGS(&MediaSource));
469 Если (FAILED(Result))
471   Вызывает UE_LOGF(LogMfMedia, Error, "Failed to query media source interface: %ls", *MfMedia::ResultToString(Result))
472   Возвращает NULL
476 Возвращает MediaSource
```

<a id="sym-461260"></a>

## MfMedia::ResultToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 480 · function

```
FString MfMedia::ResultToString(HRESULT Result)
```

AST · строки 480–552

```
482 Объявляет — void* DllHandle = nullptr;
485 Если (HRESULT_FACILITY(Result) == FACILITY_MF)
487   Объявляет — const LONG Code = HRESULT_CODE(Result);
489   Если (((Code >= 0) && (Code <= 1199)) || ((Code >= 3000) && (Code <= 13999)))
491     Объявляет — static void* WmErrorDll = nullptr;
493     Если (WmErrorDll == nullptr)
495       Записывает в WmErrorDll значение FPlatformProcess::GetDllHandle(TEXT("wmerror.dll"))
498     Записывает в DllHandle значение WmErrorDll
500   Иначе
500     Если ((Code >= 2000) && (Code <= 2999))
502       Объявляет — static void* AsfErrorDll = nullptr;
504       Если (AsfErrorDll == nullptr)
506         Записывает в AsfErrorDll значение FPlatformProcess::GetDllHandle(TEXT("asferror.dll"))
509       Записывает в DllHandle значение AsfErrorDll
511     Иначе
511       Если ((Code >= 14000) & (Code <= 44999))
513         Объявляет — static void* MfErrorDll = nullptr;
515         Если (MfErrorDll == nullptr)
517           Записывает в MfErrorDll значение FPlatformProcess::GetDllHandle(TEXT("mferror.dll"))
520         Записывает в DllHandle значение MfErrorDll
524 Объявляет — TCHAR Buffer[1024];
525 Записывает в Buffer[0] значение TEXT('\0')
526 Объявляет — DWORD BufferLength = 0;
529 Если (DllHandle != nullptr)
531   Записывает в BufferLength значение FormatMessage(FORMAT_MESSAGE_FROM_HMODULE | FORMAT_MESSAGE_IGNORE_INSERTS, DllHandle, Result, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), Buffer, 1024, NULL)
533 Иначе
535   Записывает в BufferLength значение FormatMessage(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, NULL, Result, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), Buffer, 1024, NULL)
538 Если (BufferLength == 0)
540   Возвращает FString::Printf(TEXT("0x%08x"), Result)
544 Объявляет — TCHAR* NewLine = FCString::Strchr(Buffer, TEXT('\r'));
546 Если (NewLine != nullptr)
548   Записывает в *NewLine значение TEXT('\0')
551 Возвращает Buffer
```

<a id="sym-461261"></a>

## MfMedia::SubTypeToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.cpp, строка 555 · function

```
FString MfMedia::SubTypeToString(const GUID & SubType)
```

AST · строки 555–897

```
557 Если (SubType == GUID_NULL)
557   Возвращает TEXT("Null")
560 Если (SubType == MFImageFormat_JPEG)
560   Возвращает TEXT("Jpeg")
561 Если (SubType == MFImageFormat_RGB32)
561   Возвращает TEXT("RGB32")
564 Если (SubType == MFStreamFormat_MPEG2Transport)
564   Возвращает TEXT("MPEG-2 Transport")
565 Если (SubType == MFStreamFormat_MPEG2Program)
565   Возвращает TEXT("MPEG-2 Program")
568 Если (SubType == MFVideoFormat_RGB32)
568   Возвращает TEXT("RGB32")
569 Если (SubType == MFVideoFormat_ARGB32)
569   Возвращает TEXT("ARGB32")
570 Если (SubType == MFVideoFormat_RGB24)
570   Возвращает TEXT("RGB24")
571 Если (SubType == MFVideoFormat_RGB555)
571   Возвращает TEXT("RGB525")
572 Если (SubType == MFVideoFormat_RGB565)
572   Возвращает TEXT("RGB565")
573 Если (SubType == MFVideoFormat_RGB8)
573   Возвращает TEXT("RGB8")
574 Если (SubType == MFVideoFormat_AI44)
574   Возвращает TEXT("AI44")
575 Если (SubType == MFVideoFormat_AYUV)
575   Возвращает TEXT("AYUV")
576 Если (SubType == MFVideoFormat_YUY2)
576   Возвращает TEXT("YUY2")
577 Если (SubType == MFVideoFormat_YVYU)
577   Возвращает TEXT("YVYU")
578 Если (SubType == MFVideoFormat_YVU9)
578   Возвращает TEXT("YVU9")
579 Если (SubType == MFVideoFormat_UYVY)
579   Возвращает TEXT("UYVY")
580 Если (SubType == MFVideoFormat_NV11)
580   Возвращает TEXT("NV11")
581 Если (SubType == MFVideoFormat_NV12)
581   Возвращает TEXT("NV12")
582 Если (SubType == MFVideoFormat_YV12)
582   Возвращает TEXT("YV12")
583 Если (SubType == MFVideoFormat_I420)
583   Возвращает TEXT("I420")
584 Если (SubType == MFVideoFormat_IYUV)
584   Возвращает TEXT("IYUV")
585 Если (SubType == MFVideoFormat_Y210)
585   Возвращает TEXT("Y210")
586 Если (SubType == MFVideoFormat_Y216)
586   Возвращает TEXT("Y216")
587 Если (SubType == MFVideoFormat_Y410)
587   Возвращает TEXT("Y410")
588 Если (SubType == MFVideoFormat_Y416)
588   Возвращает TEXT("Y416")
589 Если (SubType == MFVideoFormat_Y41P)
589   Возвращает TEXT("Y41P")
590 Если (SubType == MFVideoFormat_Y41T)
590   Возвращает TEXT("Y41T")
591 Если (SubType == MFVideoFormat_Y42T)
591   Возвращает TEXT("Y42T")
592 Если (SubType == MFVideoFormat_P210)
592   Возвращает TEXT("P210")
593 Если (SubType == MFVideoFormat_P216)
593   Возвращает TEXT("P216")
594 Если (SubType == MFVideoFormat_P010)
594   Возвращает TEXT("P010")
595 Если (SubType == MFVideoFormat_P016)
595   Возвращает TEXT("P016")
596 Если (SubType == MFVideoFormat_v210)
596   Возвращает TEXT("v210")
597 Если (SubType == MFVideoFormat_v216)
597   Возвращает TEXT("v216")
598 Если (SubType == MFVideoFormat_v410)
598   Возвращает TEXT("v410")
599 Если (SubType == MFVideoFormat_MP43)
599   Возвращает TEXT("MP43")
600 Если (SubType == MFVideoFormat_MP4S)
600   Возвращает TEXT("MP4S")
601 Если (SubType == MFVideoFormat_M4S2)
601   Возвращает TEXT("M4S2")
602 Если (SubType == MFVideoFormat_MP4V)
602   Возвращает TEXT("MP4V")
603 Если (SubType == MFVideoFormat_WMV1)
603   Возвращает TEXT("WMV1")
604 Если (SubType == MFVideoFormat_WMV2)
604   Возвращает TEXT("WMV2")
605 Если (SubType == MFVideoFormat_WMV3)
605   Возвращает TEXT("WMV3")
606 Если (SubType == MFVideoFormat_WVC1)
606   Возвращает TEXT("WVC1")
607 Если (SubType == MFVideoFormat_MSS1)
607   Возвращает TEXT("MSS1")
608 Если (SubType == MFVideoFormat_MSS2)
608   Возвращает TEXT("MSS2")
609 Если (SubType == MFVideoFormat_MPG1)
609   Возвращает TEXT("MPG1")
610 Если (SubType == MFVideoFormat_DVSL)
610   Возвращает TEXT("DVSL")
611 Если (SubType == MFVideoFormat_DVSD)
611   Возвращает TEXT("DVSD")
612 Если (SubType == MFVideoFormat_DVHD)
612   Возвращает TEXT("DVHD")
613 Если (SubType == MFVideoFormat_DV25)
613   Возвращает TEXT("DV25")
614 Если (SubType == MFVideoFormat_DV50)
614   Возвращает TEXT("DV50")
615 Если (SubType == MFVideoFormat_DVH1)
615   Возвращает TEXT("DVH1")
616 Если (SubType == MFVideoFormat_DVC)
616   Возвращает TEXT("DVC")
617 Если (SubType == MFVideoFormat_H264)
617   Возвращает TEXT("H264")
618 Если (SubType == MFVideoFormat_MJPG)
618   Возвращает TEXT("MJPG")
619 Если (SubType == MFVideoFormat_420O)
619   Возвращает TEXT("420O")
621 Ветка препроцессора — #if (WINVER >= _WIN32_WINNT_WIN8)
622   Если (SubType == MFVideoFormat_H263)
622     Возвращает TEXT("H263")
625 Если (SubType == MFVideoFormat_H264_ES)
625   Возвращает TEXT("H264 ES")
626 Если (SubType == MFVideoFormat_MPEG2)
626   Возвращает TEXT("MPEG-2")
629 Если ((FMemory::Memcmp(&SubType.Data2, &MFAudioFormat_Base.Data2, 12) == 0) || (FMemory::Memcmp(&SubType.Data2, &MFMPEG4Format_Base.Data2, 12) == 0))
632   Если (SubType.Data1 == WAVE_FORMAT_UNKNOWN)
632     Возвращает TEXT("Unknown Audio Format")
633   Если (SubType.Data1 == WAVE_FORMAT_PCM)
633     Возвращает TEXT("PCM")
634   Если (SubType.Data1 == WAVE_FORMAT_ADPCM)
634     Возвращает TEXT("ADPCM")
635   Если (SubType.Data1 == WAVE_FORMAT_IEEE_FLOAT)
635     Возвращает TEXT("IEEE Float")
636   Если (SubType.Data1 == WAVE_FORMAT_VSELP)
636     Возвращает TEXT("VSELP")
637   Если (SubType.Data1 == WAVE_FORMAT_IBM_CVSD)
637     Возвращает TEXT("IBM CVSD")
638   Если (SubType.Data1 == WAVE_FORMAT_ALAW)
638     Возвращает TEXT("aLaw")
639   Если (SubType.Data1 == WAVE_FORMAT_MULAW)
639     Возвращает TEXT("uLaw")
640   Если (SubType.Data1 == WAVE_FORMAT_DTS)
640     Возвращает TEXT("DTS")
641   Если (SubType.Data1 == WAVE_FORMAT_DRM)
641     Возвращает TEXT("DRM")
642   Если (SubType.Data1 == WAVE_FORMAT_WMAVOICE9)
642     Возвращает TEXT("WMA Voice 9")
643   Если (SubType.Data1 == WAVE_FORMAT_WMAVOICE10)
643     Возвращает TEXT("WMA Voice 10")
644   Если (SubType.Data1 == WAVE_FORMAT_OKI_ADPCM)
644     Возвращает TEXT("OKI ADPCM")
645   Если (SubType.Data1 == WAVE_FORMAT_DVI_ADPCM)
645     Возвращает TEXT("Intel DVI ADPCM")
646   Если (SubType.Data1 == WAVE_FORMAT_IMA_ADPCM)
646     Возвращает TEXT("Intel IMA ADPCM")
647   Если (SubType.Data1 == WAVE_FORMAT_MEDIASPACE_ADPCM)
647     Возвращает TEXT("Videologic ADPCM")
648   Если (SubType.Data1 == WAVE_FORMAT_SIERRA_ADPCM)
648     Возвращает TEXT("Sierra ADPCM")
649   Если (SubType.Data1 == WAVE_FORMAT_G723_ADPCM)
649     Возвращает TEXT("G723 ADPCM")
650   Если (SubType.Data1 == WAVE_FORMAT_DIGISTD)
650     Возвращает TEXT("DIGISTD")
651   Если (SubType.Data1 == WAVE_FORMAT_DIGIFIX)
651     Возвращает TEXT("DIGIFIX")
652   Если (SubType.Data1 == WAVE_FORMAT_DIALOGIC_OKI_ADPCM)
652     Возвращает TEXT("Dialogic ADPCM")
653   Если (SubType.Data1 == WAVE_FORMAT_MEDIAVISION_ADPCM)
653     Возвращает TEXT("Media Vision ADPCM")
654   Если (SubType.Data1 == WAVE_FORMAT_CU_CODEC)
654     Возвращает TEXT("HP CU Codec")
655   Если (SubType.Data1 == WAVE_FORMAT_HP_DYN_VOICE)
655     Возвращает TEXT("HP DynVoice")
656   Если (SubType.Data1 == WAVE_FORMAT_YAMAHA_ADPCM)
656     Возвращает TEXT("Yamaha ADPCM")
657   Если (SubType.Data1 == WAVE_FORMAT_SONARC)
657     Возвращает TEXT("Sonarc")
658   Если (SubType.Data1 == WAVE_FORMAT_DSPGROUP_TRUESPEECH)
658     Возвращает TEXT("DPS Group TrueSpeech")
659   Если (SubType.Data1 == WAVE_FORMAT_ECHOSC1)
659     Возвращает TEXT("Echo Speech 1")
660   Если (SubType.Data1 == WAVE_FORMAT_AUDIOFILE_AF36)
660     Возвращает TEXT("AF36")
661   Если (SubType.Data1 == WAVE_FORMAT_APTX)
661     Возвращает TEXT("APTX")
662   Если (SubType.Data1 == WAVE_FORMAT_AUDIOFILE_AF10)
662     Возвращает TEXT("AF10")
663   Если (SubType.Data1 == WAVE_FORMAT_PROSODY_1612)
663     Возвращает TEXT("Prosody 1622")
664   Если (SubType.Data1 == WAVE_FORMAT_LRC)
664     Возвращает TEXT("LRC")
665   Если (SubType.Data1 == WAVE_FORMAT_DOLBY_AC2)
665     Возвращает TEXT("Dolby AC2")
666   Если (SubType.Data1 == WAVE_FORMAT_GSM610)
666     Возвращает TEXT("GSM 610")
667   Если (SubType.Data1 == WAVE_FORMAT_MSNAUDIO)
667     Возвращает TEXT("MSN Audio")
668   Если (SubType.Data1 == WAVE_FORMAT_ANTEX_ADPCME)
668     Возвращает TEXT("Antex ADPCME")
669   Если (SubType.Data1 == WAVE_FORMAT_CONTROL_RES_VQLPC)
669     Возвращает TEXT("Control Resources VQLPC")
670   Если (SubType.Data1 == WAVE_FORMAT_DIGIREAL)
670     Возвращает TEXT("DigiReal")
671   Если (SubType.Data1 == WAVE_FORMAT_DIGIADPCM)
671     Возвращает TEXT("DigiADPCM")
672   Если (SubType.Data1 == WAVE_FORMAT_CONTROL_RES_CR10)
672     Возвращает TEXT("Control Resources CR10")
673   Если (SubType.Data1 == WAVE_FORMAT_NMS_VBXADPCM)
673     Возвращает TEXT("VBX ADPCM")
674   Если (SubType.Data1 == WAVE_FORMAT_CS_IMAADPCM)
674     Возвращает TEXT("Crystal IMA ADPCM")
675   Если (SubType.Data1 == WAVE_FORMAT_ECHOSC3)
675     Возвращает TEXT("Echo Speech 3")
676   Если (SubType.Data1 == WAVE_FORMAT_ROCKWELL_ADPCM)
676     Возвращает TEXT("Rockwell ADPCM")
677   Если (SubType.Data1 == WAVE_FORMAT_ROCKWELL_DIGITALK)
677     Возвращает TEXT("Rockwell DigiTalk")
678   Если (SubType.Data1 == WAVE_FORMAT_XEBEC)
678     Возвращает TEXT("Xebec")
679   Если (SubType.Data1 == WAVE_FORMAT_G721_ADPCM)
679     Возвращает TEXT("G721 ADPCM")
680   Если (SubType.Data1 == WAVE_FORMAT_G728_CELP)
680     Возвращает TEXT("G728 CELP")
681   Если (SubType.Data1 == WAVE_FORMAT_MSG723)
681     Возвращает TEXT("MSG723")
682   Если (SubType.Data1 == WAVE_FORMAT_INTEL_G723_1)
682     Возвращает TEXT("Intel G723.1")
683   Если (SubType.Data1 == WAVE_FORMAT_INTEL_G729)
683     Возвращает TEXT("Intel G729")
684   Если (SubType.Data1 == WAVE_FORMAT_SHARP_G726)
684     Возвращает TEXT("Sharp G726")
685   Если (SubType.Data1 == WAVE_FORMAT_MPEG)
685     Возвращает TEXT("MPEG")
686   Если (SubType.Data1 == WAVE_FORMAT_RT24)
686     Возвращает TEXT("InSoft RT24")
687   Если (SubType.Data1 == WAVE_FORMAT_PAC)
687     Возвращает TEXT("InSoft PAC")
688   Если (SubType.Data1 == WAVE_FORMAT_MPEGLAYER3)
688     Возвращает TEXT("MPEG Layer 3")
689   Если (SubType.Data1 == WAVE_FORMAT_LUCENT_G723)
689     Возвращает TEXT("Lucent G723")
690   Если (SubType.Data1 == WAVE_FORMAT_CIRRUS)
690     Возвращает TEXT("Cirrus Logic")
691   Если (SubType.Data1 == WAVE_FORMAT_ESPCM)
691     Возвращает TEXT("ESS PCM")
692   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE)
692     Возвращает TEXT("Voxware")
693   Если (SubType.Data1 == WAVE_FORMAT_CANOPUS_ATRAC)
693     Возвращает TEXT("Canopus ATRAC")
694   Если (SubType.Data1 == WAVE_FORMAT_G726_ADPCM)
694     Возвращает TEXT("APICOM G726")
695   Если (SubType.Data1 == WAVE_FORMAT_G722_ADPCM)
695     Возвращает TEXT("APICOM G722")
696   Если (SubType.Data1 == WAVE_FORMAT_DSAT)
696     Возвращает TEXT("DSAT")
697   Если (SubType.Data1 == WAVE_FORMAT_DSAT_DISPLAY)
697     Возвращает TEXT("DSAT Display")
698   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_BYTE_ALIGNED)
698     Возвращает TEXT("Voxware Byte Aligned")
699   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC8)
699     Возвращает TEXT("Voxware AC8")
700   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC10)
700     Возвращает TEXT("Voxware AC10")
701   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC16)
701     Возвращает TEXT("Voxware AC16")
702   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_AC20)
702     Возвращает TEXT("Voxware AC20")
703   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT24)
703     Возвращает TEXT("Voxware RT24")
704   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT29)
704     Возвращает TEXT("Voxware RT29")
705   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT29HW)
705     Возвращает TEXT("Voxware RT29HW")
706   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_VR12)
706     Возвращает TEXT("Voxware VR12")
707   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_VR18)
707     Возвращает TEXT("Voxware VR18")
708   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_TQ40)
708     Возвращает TEXT("Voxware TQ40")
709   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_SC3)
709     Возвращает TEXT("Voxware SC3")
710   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_SC3_1)
710     Возвращает TEXT("Voxware SC3.1")
711   Если (SubType.Data1 == WAVE_FORMAT_SOFTSOUND)
711     Возвращает TEXT("Softsound")
712   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_TQ60)
712     Возвращает TEXT("Voxware TQ60")
713   Если (SubType.Data1 == WAVE_FORMAT_MSRT24)
713     Возвращает TEXT("MSRT24")
714   Если (SubType.Data1 == WAVE_FORMAT_G729A)
714     Возвращает TEXT("AT&T G729A")
715   Если (SubType.Data1 == WAVE_FORMAT_MVI_MVI2)
715     Возвращает TEXT("NVI2")
716   Если (SubType.Data1 == WAVE_FORMAT_DF_G726)
716     Возвращает TEXT("DataFusion G726")
717   Если (SubType.Data1 == WAVE_FORMAT_DF_GSM610)
717     Возвращает TEXT("DataFusion GSM610")
718   Если (SubType.Data1 == WAVE_FORMAT_ISIAUDIO)
718     Возвращает TEXT("Iterated Systems")
719   Если (SubType.Data1 == WAVE_FORMAT_ONLIVE)
719     Возвращает TEXT("OnLive!")
720   Если (SubType.Data1 == WAVE_FORMAT_MULTITUDE_FT_SX20)
720     Возвращает TEXT("Multitude FT SX20")
721   Если (SubType.Data1 == WAVE_FORMAT_INFOCOM_ITS_G721_ADPCM)
721     Возвращает TEXT("Infocom ITS G721 ADPCM")
722   Если (SubType.Data1 == WAVE_FORMAT_CONVEDIA_G729)
722     Возвращает TEXT("Convedia G729")
723   Если (SubType.Data1 == WAVE_FORMAT_CONGRUENCY)
723     Возвращает TEXT("Congruency")
724   Если (SubType.Data1 == WAVE_FORMAT_SBC24)
724     Возвращает TEXT("SBC24")
725   Если (SubType.Data1 == WAVE_FORMAT_DOLBY_AC3_SPDIF)
725     Возвращает TEXT("Dolby AC3 SPDIF")
726   Если (SubType.Data1 == WAVE_FORMAT_MEDIASONIC_G723)
726     Возвращает TEXT("MediaSonic G723")
727   Если (SubType.Data1 == WAVE_FORMAT_PROSODY_8KBPS)
727     Возвращает TEXT("Prosody 8kps")
728   Если (SubType.Data1 == WAVE_FORMAT_ZYXEL_ADPCM)
728     Возвращает TEXT("ZyXEL ADPCM")
729   Если (SubType.Data1 == WAVE_FORMAT_PHILIPS_LPCBB)
729     Возвращает TEXT("Philips LPCBB")
730   Если (SubType.Data1 == WAVE_FORMAT_PACKED)
730     Возвращает TEXT("Studer Packed")
731   Если (SubType.Data1 == WAVE_FORMAT_MALDEN_PHONYTALK)
731     Возвращает TEXT("Malden PhonyTalk")
732   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_GSM)
732     Возвращает TEXT("Racal GSM")
733   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_G720_A)
733     Возвращает TEXT("Racal G720.A")
734   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_G723_1)
734     Возвращает TEXT("Racal G723.1")
735   Если (SubType.Data1 == WAVE_FORMAT_RACAL_RECORDER_TETRA_ACELP)
735     Возвращает TEXT("Racal Tetra ACELP")
736   Если (SubType.Data1 == WAVE_FORMAT_NEC_AAC)
736     Возвращает TEXT("NEC AAC")
737   Если (SubType.Data1 == WAVE_FORMAT_RAW_AAC1)
737     Возвращает TEXT("Raw AAC-1")
738   Если (SubType.Data1 == WAVE_FORMAT_RHETOREX_ADPCM)
738     Возвращает TEXT("Rhetorex ADPCM")
739   Если (SubType.Data1 == WAVE_FORMAT_IRAT)
739     Возвращает TEXT("BeCubed IRAT")
740   Если (SubType.Data1 == WAVE_FORMAT_VIVO_G723)
740     Возвращает TEXT("Vivo G723")
741   Если (SubType.Data1 == WAVE_FORMAT_VIVO_SIREN)
741     Возвращает TEXT("vivo Siren")
742   Если (SubType.Data1 == WAVE_FORMAT_PHILIPS_CELP)
742     Возвращает TEXT("Philips Celp")
743   Если (SubType.Data1 == WAVE_FORMAT_PHILIPS_GRUNDIG)
743     Возвращает TEXT("Philips Grundig")
744   Если (SubType.Data1 == WAVE_FORMAT_DIGITAL_G723)
744     Возвращает TEXT("DEC G723")
745   Если (SubType.Data1 == WAVE_FORMAT_SANYO_LD_ADPCM)
745     Возвращает TEXT("Sanyo ADPCM")
746   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_ACEPLNET)
746     Возвращает TEXT("Sipro Lab ACEPLNET")
747   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_ACELP4800)
747     Возвращает TEXT("Sipro Lab ACELP4800")
748   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_ACELP8V3)
748     Возвращает TEXT("Sipro Lab ACELP8v3")
749   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_G729)
749     Возвращает TEXT("Spiro Lab G729")
750   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_G729A)
750     Возвращает TEXT("Spiro Lab G729A")
751   Если (SubType.Data1 == WAVE_FORMAT_SIPROLAB_KELVIN)
751     Возвращает TEXT("Spiro Lab Kelvin")
752   Если (SubType.Data1 == WAVE_FORMAT_VOICEAGE_AMR)
752     Возвращает TEXT("VoiceAge AMR")
753   Если (SubType.Data1 == WAVE_FORMAT_G726ADPCM)
753     Возвращает TEXT("Dictaphone G726 ADPCM")
754   Если (SubType.Data1 == WAVE_FORMAT_DICTAPHONE_CELP68)
754     Возвращает TEXT("Dictaphone CELP68")
755   Если (SubType.Data1 == WAVE_FORMAT_DICTAPHONE_CELP54)
755     Возвращает TEXT("Dictaphone CELP54")
756   Если (SubType.Data1 == WAVE_FORMAT_QUALCOMM_PUREVOICE)
756     Возвращает TEXT("Qualcomm PureVoice")
757   Если (SubType.Data1 == WAVE_FORMAT_QUALCOMM_HALFRATE)
757     Возвращает TEXT("Qualcomm Half-Rate")
758   Если (SubType.Data1 == WAVE_FORMAT_TUBGSM)
758     Возвращает TEXT("Ring Zero Systems TUBGSM")
759   Если (SubType.Data1 == WAVE_FORMAT_MSAUDIO1)
759     Возвращает TEXT("Microsoft Audio 1")
760   Если (SubType.Data1 == WAVE_FORMAT_WMAUDIO2)
760     Возвращает TEXT("Windows Media Audio 2")
761   Если (SubType.Data1 == WAVE_FORMAT_WMAUDIO3)
761     Возвращает TEXT("Windows Media Audio 3")
762   Если (SubType.Data1 == WAVE_FORMAT_WMAUDIO_LOSSLESS)
762     Возвращает TEXT("Window Media Audio Lossless")
763   Если (SubType.Data1 == WAVE_FORMAT_WMASPDIF)
763     Возвращает TEXT("Windows Media Audio SPDIF")
764   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_ADPCM)
764     Возвращает TEXT("Unisys ADPCM")
765   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_ULAW)
765     Возвращает TEXT("Unisys uLaw")
766   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_ALAW)
766     Возвращает TEXT("Unisys aLaw")
767   Если (SubType.Data1 == WAVE_FORMAT_UNISYS_NAP_16K)
767     Возвращает TEXT("Unisys 16k")
768   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC008)
768     Возвращает TEXT("SyCom ACM SYC008")
769   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC701_G726L)
769     Возвращает TEXT("SyCom ACM SYC701 G726L")
770   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC701_CELP54)
770     Возвращает TEXT("SyCom ACM SYC701 CELP54")
771   Если (SubType.Data1 == WAVE_FORMAT_SYCOM_ACM_SYC701_CELP68)
771     Возвращает TEXT("SyCom ACM SYC701 CELP68")
772   Если (SubType.Data1 == WAVE_FORMAT_KNOWLEDGE_ADVENTURE_ADPCM)
772     Возвращает TEXT("Knowledge Adventure ADPCM")
773   Если (SubType.Data1 == WAVE_FORMAT_FRAUNHOFER_IIS_MPEG2_AAC)
773     Возвращает TEXT("Fraunhofer MPEG-2 AAC")
774   Если (SubType.Data1 == WAVE_FORMAT_DTS_DS)
774     Возвращает TEXT("DTS DS")
775   Если (SubType.Data1 == WAVE_FORMAT_CREATIVE_ADPCM)
775     Возвращает TEXT("Creative Labs ADPCM")
776   Если (SubType.Data1 == WAVE_FORMAT_CREATIVE_FASTSPEECH8)
776     Возвращает TEXT("Creative Labs FastSpeech 8")
777   Если (SubType.Data1 == WAVE_FORMAT_CREATIVE_FASTSPEECH10)
777     Возвращает TEXT("Creative Labs FastSpeech 10")
778   Если (SubType.Data1 == WAVE_FORMAT_UHER_ADPCM)
778     Возвращает TEXT("UHER ADPCM")
779   Если (SubType.Data1 == WAVE_FORMAT_ULEAD_DV_AUDIO)
779     Возвращает TEXT("Ulead DV Audio")
780   Если (SubType.Data1 == WAVE_FORMAT_ULEAD_DV_AUDIO_1)
780     Возвращает TEXT("Ulead DV Audio.1")
781   Если (SubType.Data1 == WAVE_FORMAT_QUARTERDECK)
781     Возвращает TEXT("Quarterdeck")
782   Если (SubType.Data1 == WAVE_FORMAT_ILINK_VC)
782     Возвращает TEXT("I-link VC")
783   Если (SubType.Data1 == WAVE_FORMAT_RAW_SPORT)
783     Возвращает TEXT("RAW SPORT")
784   Если (SubType.Data1 == WAVE_FORMAT_ESST_AC3)
784     Возвращает TEXT("ESS Technology AC3")
785   Если (SubType.Data1 == WAVE_FORMAT_GENERIC_PASSTHRU)
785     Возвращает TEXT("Generic Passthrough")
786   Если (SubType.Data1 == WAVE_FORMAT_IPI_HSX)
786     Возвращает TEXT("IPI HSX")
787   Если (SubType.Data1 == WAVE_FORMAT_IPI_RPELP)
787     Возвращает TEXT("IPI RPELP")
788   Если (SubType.Data1 == WAVE_FORMAT_CS2)
788     Возвращает TEXT("Consistent Software 2")
789   Если (SubType.Data1 == WAVE_FORMAT_SONY_SCX)
789     Возвращает TEXT("Sony SCX")
790   Если (SubType.Data1 == WAVE_FORMAT_SONY_SCY)
790     Возвращает TEXT("Sony SCY")
791   Если (SubType.Data1 == WAVE_FORMAT_SONY_ATRAC3)
791     Возвращает TEXT("Sony ATRAC3")
792   Если (SubType.Data1 == WAVE_FORMAT_SONY_SPC)
792     Возвращает TEXT("Sony SPC")
793   Если (SubType.Data1 == WAVE_FORMAT_TELUM_AUDIO)
793     Возвращает TEXT("Telum Audio")
794   Если (SubType.Data1 == WAVE_FORMAT_TELUM_IA_AUDIO)
794     Возвращает TEXT("Telum IA Audio")
795   Если (SubType.Data1 == WAVE_FORMAT_NORCOM_VOICE_SYSTEMS_ADPCM)
795     Возвращает TEXT("Norcom ADPCM")
796   Если (SubType.Data1 == WAVE_FORMAT_FM_TOWNS_SND)
796     Возвращает TEXT("Fujitsu Towns Sound")
797   Если (SubType.Data1 == WAVE_FORMAT_MICRONAS)
797     Возвращает TEXT("Micronas")
798   Если (SubType.Data1 == WAVE_FORMAT_MICRONAS_CELP833)
798     Возвращает TEXT("Micronas CELP833")
799   Если (SubType.Data1 == WAVE_FORMAT_BTV_DIGITAL)
799     Возвращает TEXT("Brooktree Digital")
800   Если (SubType.Data1 == WAVE_FORMAT_INTEL_MUSIC_CODER)
800     Возвращает TEXT("Intel Music Coder")
801   Если (SubType.Data1 == WAVE_FORMAT_INDEO_AUDIO)
801     Возвращает TEXT("Indeo Audio")
802   Если (SubType.Data1 == WAVE_FORMAT_QDESIGN_MUSIC)
802     Возвращает TEXT("QDesign Music")
803   Если (SubType.Data1 == WAVE_FORMAT_ON2_VP7_AUDIO)
803     Возвращает TEXT("On2 VP7")
804   Если (SubType.Data1 == WAVE_FORMAT_ON2_VP6_AUDIO)
804     Возвращает TEXT("On2 VP6")
805   Если (SubType.Data1 == WAVE_FORMAT_VME_VMPCM)
805     Возвращает TEXT("AT&T VME VMPCM")
806   Если (SubType.Data1 == WAVE_FORMAT_TPC)
806     Возвращает TEXT("AT&T TPC")
807   Если (SubType.Data1 == WAVE_FORMAT_LIGHTWAVE_LOSSLESS)
807     Возвращает TEXT("Lightwave Lossless")
808   Если (SubType.Data1 == WAVE_FORMAT_OLIGSM)
808     Возвращает TEXT("Olivetti GSM")
809   Если (SubType.Data1 == WAVE_FORMAT_OLIADPCM)
809     Возвращает TEXT("Olivetti ADPCM")
810   Если (SubType.Data1 == WAVE_FORMAT_OLICELP)
810     Возвращает TEXT("Olivetti CELP")
811   Если (SubType.Data1 == WAVE_FORMAT_OLISBC)
811     Возвращает TEXT("Olivetti SBC")
812   Если (SubType.Data1 == WAVE_FORMAT_OLIOPR)
812     Возвращает TEXT("Olivetti OPR")
813   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC)
813     Возвращает TEXT("Lernout & Hauspie")
814   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_CELP)
814     Возвращает TEXT("Lernout & Hauspie CELP")
815   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_SBC8)
815     Возвращает TEXT("Lernout & Hauspie SBC8")
816   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_SBC12)
816     Возвращает TEXT("Lernout & Hauspie SBC12")
817   Если (SubType.Data1 == WAVE_FORMAT_LH_CODEC_SBC16)
817     Возвращает TEXT("Lernout & Hauspie SBC16")
818   Если (SubType.Data1 == WAVE_FORMAT_NORRIS)
818     Возвращает TEXT("Norris")
819   Если (SubType.Data1 == WAVE_FORMAT_ISIAUDIO_2)
819     Возвращает TEXT("ISIAudio 2")
820   Если (SubType.Data1 == WAVE_FORMAT_SOUNDSPACE_MUSICOMPRESS)
820     Возвращает TEXT("AT&T SoundSpace Musicompress")
821   Если (SubType.Data1 == WAVE_FORMAT_MPEG_ADTS_AAC)
821     Возвращает TEXT("MPEG ADT5 AAC")
822   Если (SubType.Data1 == WAVE_FORMAT_MPEG_RAW_AAC)
822     Возвращает TEXT("MPEG RAW AAC")
823   Если (SubType.Data1 == WAVE_FORMAT_MPEG_LOAS)
823     Возвращает TEXT("MPEG LOAS")
824   Если (SubType.Data1 == WAVE_FORMAT_NOKIA_MPEG_ADTS_AAC)
824     Возвращает TEXT("Nokia MPEG ADT5 AAC")
825   Если (SubType.Data1 == WAVE_FORMAT_NOKIA_MPEG_RAW_AAC)
825     Возвращает TEXT("Nokia MPEG RAW AAC")
826   Если (SubType.Data1 == WAVE_FORMAT_VODAFONE_MPEG_ADTS_AAC)
826     Возвращает TEXT("Vodafone MPEG ADTS AAC")
827   Если (SubType.Data1 == WAVE_FORMAT_VODAFONE_MPEG_RAW_AAC)
827     Возвращает TEXT("Vodafone MPEG RAW AAC")
828   Если (SubType.Data1 == WAVE_FORMAT_MPEG_HEAAC)
828     Возвращает TEXT("MPEG HEAAC")
829   Если (SubType.Data1 == WAVE_FORMAT_VOXWARE_RT24_SPEECH)
829     Возвращает TEXT("voxware RT24 Speech")
830   Если (SubType.Data1 == WAVE_FORMAT_SONICFOUNDRY_LOSSLESS)
830     Возвращает TEXT("Sonic Foundry Lossless")
831   Если (SubType.Data1 == WAVE_FORMAT_INNINGS_TELECOM_ADPCM)
831     Возвращает TEXT("Innings ADPCM")
832   Если (SubType.Data1 == WAVE_FORMAT_LUCENT_SX8300P)
832     Возвращает TEXT("Lucent SX8300P")
833   Если (SubType.Data1 == WAVE_FORMAT_LUCENT_SX5363S)
833     Возвращает TEXT("Lucent SX5363S")
834   Если (SubType.Data1 == WAVE_FORMAT_CUSEEME)
834     Возвращает TEXT("CUSeeMe")
835   Если (SubType.Data1 == WAVE_FORMAT_NTCSOFT_ALF2CM_ACM)
835     Возвращает TEXT("NTCSoft ALF2CM ACM")
836   Если (SubType.Data1 == WAVE_FORMAT_DVM)
836     Возвращает TEXT("FAST Multimedia DVM")
837   Если (SubType.Data1 == WAVE_FORMAT_DTS2)
837     Возвращает TEXT("DTS2")
838   Если (SubType.Data1 == WAVE_FORMAT_MAKEAVIS)
838     Возвращает TEXT("MAKEAVIS")
839   Если (SubType.Data1 == WAVE_FORMAT_DIVIO_MPEG4_AAC)
839     Возвращает TEXT("Divio MPEG-4 AAC")
840   Если (SubType.Data1 == WAVE_FORMAT_NOKIA_ADAPTIVE_MULTIRATE)
840     Возвращает TEXT("Nokia Adaptive Multirate")
841   Если (SubType.Data1 == WAVE_FORMAT_DIVIO_G726)
841     Возвращает TEXT("Divio G726")
842   Если (SubType.Data1 == WAVE_FORMAT_LEAD_SPEECH)
842     Возвращает TEXT("LEAD Speech")
843   Если (SubType.Data1 == WAVE_FORMAT_LEAD_VORBIS)
843     Возвращает TEXT("LEAD Vorbis")
844   Если (SubType.Data1 == WAVE_FORMAT_WAVPACK_AUDIO)
844     Возвращает TEXT("xiph.org WavPack")
845   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_1)
845     Возвращает TEXT("Ogg Vorbis Mode 1")
846   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_2)
846     Возвращает TEXT("Ogg Vorbis Mode 2")
847   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_3)
847     Возвращает TEXT("Ogg Vorbis Mode 3")
848   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_1_PLUS)
848     Возвращает TEXT("Ogg Vorbis Mode 1 Plus")
849   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_2_PLUS)
849     Возвращает TEXT("Ogg Vorbis Mode 2 Plus")
850   Если (SubType.Data1 == WAVE_FORMAT_OGG_VORBIS_MODE_3_PLUS)
850     Возвращает TEXT("Ogg Vorbis Mode 3 Plus")
851   Если (SubType.Data1 == WAVE_FORMAT_3COM_NBX)
851     Возвращает TEXT("3COM NBX")
852   Если (SubType.Data1 == WAVE_FORMAT_FAAD_AAC)
852     Возвращает TEXT("FAAD AAC")
853   Если (SubType.Data1 == WAVE_FORMAT_GSM_AMR_CBR)
853     Возвращает TEXT("GSMA/3GPP CBR")
854   Если (SubType.Data1 == WAVE_FORMAT_GSM_AMR_VBR_SID)
854     Возвращает TEXT("GSMA/3GPP VBR SID")
855   Если (SubType.Data1 == WAVE_FORMAT_COMVERSE_INFOSYS_G723_1)
855     Возвращает TEXT("Converse Infosys G723.1")
856   Если (SubType.Data1 == WAVE_FORMAT_COMVERSE_INFOSYS_AVQSBC)
856     Возвращает TEXT("Converse Infosys AVQSBC")
857   Если (SubType.Data1 == WAVE_FORMAT_COMVERSE_INFOSYS_SBC)
857     Возвращает TEXT("Converse Infosys SBC")
858   Если (SubType.Data1 == WAVE_FORMAT_SYMBOL_G729_A)
858     Возвращает TEXT("Symbol Technologies G729.A")
859   Если (SubType.Data1 == WAVE_FORMAT_VOICEAGE_AMR_WB)
859     Возвращает TEXT("VoiceAge AMR Wideband")
860   Если (SubType.Data1 == WAVE_FORMAT_INGENIENT_G726)
860     Возвращает TEXT("Ingenient G726")
861   Если (SubType.Data1 == WAVE_FORMAT_MPEG4_AAC)
861     Возвращает TEXT("MPEG-4 AAC")
862   Если (SubType.Data1 == WAVE_FORMAT_ENCORE_G726)
862     Возвращает TEXT("Encore G726")
863   Если (SubType.Data1 == WAVE_FORMAT_ZOLL_ASAO)
863     Возвращает TEXT("ZOLL Medical ASAO")
864   Если (SubType.Data1 == WAVE_FORMAT_SPEEX_VOICE)
864     Возвращает TEXT("xiph.org Speex Voice")
865   Если (SubType.Data1 == WAVE_FORMAT_VIANIX_MASC)
865     Возвращает TEXT("Vianix MASC")
866   Если (SubType.Data1 == WAVE_FORMAT_WM9_SPECTRUM_ANALYZER)
866     Возвращает TEXT("Windows Media 9 Spectrum Analyzer")
867   Если (SubType.Data1 == WAVE_FORMAT_WMF_SPECTRUM_ANAYZER)
867     Возвращает TEXT("Windows Media Foundation Spectrum Analyzer")
868   Если (SubType.Data1 == WAVE_FORMAT_GSM_610)
868     Возвращает TEXT("GSM 610")
869   Если (SubType.Data1 == WAVE_FORMAT_GSM_620)
869     Возвращает TEXT("GSM 620")
870   Если (SubType.Data1 == WAVE_FORMAT_GSM_660)
870     Возвращает TEXT("GSM 660")
871   Если (SubType.Data1 == WAVE_FORMAT_GSM_690)
871     Возвращает TEXT("GSM 690")
872   Если (SubType.Data1 == WAVE_FORMAT_GSM_ADAPTIVE_MULTIRATE_WB)
872     Возвращает TEXT("GSM Adaptive Multirate Wideband")
873   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_G722)
873     Возвращает TEXT("Polycom G722")
874   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_G728)
874     Возвращает TEXT("Polycom G728")
876   Если (SubType.Data1 == WAVE_FORMAT_POLYCOM_SIREN)
876     Возвращает TEXT("Polycom Siren")
877   Если (SubType.Data1 == WAVE_FORMAT_GLOBAL_IP_ILBC)
877     Возвращает TEXT("Global IP ILBC")
878   Если (SubType.Data1 == WAVE_FORMAT_RADIOTIME_TIME_SHIFT_RADIO)
878     Возвращает TEXT("RadioTime")
879   Если (SubType.Data1 == WAVE_FORMAT_NICE_ACA)
879     Возвращает TEXT("Nice Systems ACA")
880   Если (SubType.Data1 == WAVE_FORMAT_NICE_ADPCM)
880     Возвращает TEXT("Nice Systems ADPCM")
881   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G721)
881     Возвращает TEXT("Vocord G721")
882   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G726)
882     Возвращает TEXT("Vocord G726")
883   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G722_1)
883     Возвращает TEXT("Vocord G722.1")
884   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G728)
884     Возвращает TEXT("Vocord G728")
885   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G729)
885     Возвращает TEXT("Vocord G729")
886   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G729_A)
886     Возвращает TEXT("Vocord G729.A")
887   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_G723_1)
887     Возвращает TEXT("Vocord G723.1")
888   Если (SubType.Data1 == WAVE_FORMAT_VOCORD_LBC)
888     Возвращает TEXT("Vocord LBC")
889   Если (SubType.Data1 == WAVE_FORMAT_NICE_G728)
889     Возвращает TEXT("Nice Systems G728")
890   Если (SubType.Data1 == WAVE_FORMAT_FRACE_TELECOM_G729)
890     Возвращает TEXT("France Telecom G729")
891   Если (SubType.Data1 == WAVE_FORMAT_CODIAN)
891     Возвращает TEXT("CODIAN")
892   Если (SubType.Data1 == WAVE_FORMAT_FLAC)
892     Возвращает TEXT("flac.sourceforge.net")
896 Возвращает FString::Printf(TEXT("%s (%s)"), *GuidToString(SubType), *FourccToString(SubType.Data1))
```

<a id="sym-461262"></a>

## MfMedia::CreateOutputType

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 29 · prototype

```
TComPtr<IMFMediaType> MfMedia::CreateOutputType(const GUID & MajorType,const GUID & SubType,bool AllowNonStandardCodecs)
```

[Разбор связанной реализации](symbols-0462.md#sym-461254)

Комментарий исходника

```
Create an output media type for the given input media type.

@param MajorType The output's major type, i.e. audio or video.
@param SubType The output's sub type, i.e. PCM or RGB32.
@param AllowNonStandardCodecs Whether non-standard codecs should be allowed.
@return The output type, or NULL on error.
```

<a id="sym-461263"></a>

## MfMedia::FourccToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 37 · prototype

```
FString MfMedia::FourccToString(unsigned long Fourcc)
```

[Разбор связанной реализации](symbols-0462.md#sym-461255)

Комментарий исходника

```
Convert a FOURCC code to string.

@param Fourcc The code to convert.
@return The corresponding string.
```

<a id="sym-461264"></a>

## MfMedia::GuidToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 45 · prototype

```
FString MfMedia::GuidToString(const GUID & Guid)
```

[Разбор связанной реализации](symbols-0462.md#sym-461256)

Комментарий исходника

```
Convert a Windows GUID to string.

@param Guid The GUID to convert.
@return The corresponding string.
```

<a id="sym-461265"></a>

## MfMedia::MajorTypeToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 53 · prototype

```
FString MfMedia::MajorTypeToString(const GUID & MajorType)
```

[Разбор связанной реализации](symbols-0462.md#sym-461257)

Комментарий исходника

```
Convert a media major type to string.

@param MajorType The major type GUID to convert.
@return The corresponding string.
```

<a id="sym-461266"></a>

## MfMedia::MediaEventToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 61 · prototype

```
FString MfMedia::MediaEventToString(MediaEventType Event)
```

[Разбор связанной реализации](symbols-0462.md#sym-461258)

Комментарий исходника

```
Convert a media event to string.

@param Event The event code to convert.
@return The corresponding string.
```

<a id="sym-461267"></a>

## MfMedia::ResolveMediaSource

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 71 · prototype

```
TComPtr<IMFMediaSource> MfMedia::ResolveMediaSource(TSharedPtr<FArchive,ESPMode::ThreadSafe> Archive,const FString & Url,bool Precache)
```

[Разбор связанной реализации](symbols-0462.md#sym-461259)

Комментарий исходника

```
Resolve a media source from an archive or URL.

@param Archive The archive to read media data from (optional).
@param Url The media source URL.
@param Precache Whether to precache media into RAM if URL is a local file.
@return The media source object, or NULL if it couldn't be resolved.
```

<a id="sym-461268"></a>

## MfMedia::ResultToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 79 · prototype

```
FString MfMedia::ResultToString(HRESULT Result)
```

[Разбор связанной реализации](symbols-0462.md#sym-461260)

Комментарий исходника

```
Convert an WMF HRESULT code to string.

@param Result The result code to convert.
@return The corresponding string.
```

<a id="sym-461269"></a>

## MfMedia::SubTypeToString

Plugins/Media/MfMedia/Source/MfMedia/Private/Mf/MfMediaUtils.h, строка 87 · prototype

```
FString MfMedia::SubTypeToString(const GUID & SubType)
```

[Разбор связанной реализации](symbols-0462.md#sym-461261)

Комментарий исходника

```
Convert a media sub-type to string.

@param SubType The sub-type GUID to convert.
@return The corresponding string.
```

<a id="sym-461270"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaModule.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogMfMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-461271"></a>

## FMfMediaModule::FMfMediaModule

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaModule.cpp, строка 36 · function

```
FMfMediaModule::FMfMediaModule()
```

AST · строки 36–38

```
37 Инициализирует — : Initialized(false)
38 Пустое тело функции.
```

<a id="sym-461272"></a>

## FMfMediaModule::CreatePlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaModule.cpp, строка 44 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FMfMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 44–53

```
46 Ветка препроцессора — #if MFMEDIA_SUPPORTED_PLATFORM
47   Если (Initialized)
49     Возвращает MakeShared<FMfMediaPlayer, ESPMode::ThreadSafe>(EventSink)
52 Возвращает nullptr
```

<a id="sym-461273"></a>

## FMfMediaModule::StartupModule

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaModule.cpp, строка 59 · function

```
void FMfMediaModule::StartupModule()
```

AST · строки 59–74

```
61 Ветка препроцессора — #if MFMEDIA_SUPPORTED_PLATFORM
63   Объявляет — HRESULT Result = MFStartup(MF_VERSION);
65   Если (FAILED(Result))
67     Вызывает UE_LOGF(LogMfMedia, Log, "Failed to initialize Xbox One Media Foundation, Error %i", Result)
69     Завершает вызов без значения
72   Записывает в Initialized значение true
```

<a id="sym-461274"></a>

## FMfMediaModule::ShutdownModule

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaModule.cpp, строка 76 · function

```
void FMfMediaModule::ShutdownModule()
```

AST · строки 76–87

```
78 Ветка препроцессора — #if MFMEDIA_SUPPORTED_PLATFORM
79   Записывает в Initialized значение false
81   Если (Initialized)
84     Вызывает MFShutdown()
```

<a id="sym-461275"></a>

## IMPLEMENT_MODULE

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FMfMediaModule,MfMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-461276"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MfMedia/Source/MfMedia/Private/MfMediaPrivate.h, строка 52 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMfMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the MfMedia module.
```

<a id="sym-461277"></a>

## FMfMediaAudioSample::FMfMediaAudioSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 31 · function

```
FMfMediaAudioSample::FMfMediaAudioSample()
```

AST · строки 31–35

```
32 Инициализирует — : BytesPerSample(0) , NumChannels(0) , SampleRate(0)
35 Пустое тело функции.
```

<a id="sym-461278"></a>

## FMfMediaAudioSample::~FMfMediaAudioSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 38 · prototype

```
FMfMediaAudioSample::~FMfMediaAudioSample()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461279"></a>

## FMfMediaAudioSample::Initialize

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 48 · function

```
bool FMfMediaAudioSample::Initialize(IMFMediaType & InMediaType,IMFSample & InSample,uint32 InNumChannels,uint32 InSampleRate)
```

AST · строки 48–101

```
50 Если (!InitializeSample(InSample))
52   Возвращает false
56 Записывает в BytesPerSample значение ::MFGetAttributeUINT32(&InMediaType, MF_MT_AUDIO_BITS_PER_SAMPLE, 0) >> 3
57 Записывает в NumChannels значение InNumChannels
58 Записывает в SampleRate значение InSampleRate
60 Если ((BytesPerSample == 0) || (NumChannels == 0) || (SampleRate == 0))
62   Возвращает false
66 Объявляет — TComPtr<IMFMediaBuffer> Buffer = NULL;
68 Объявляет — HRESULT Result = InSample.ConvertToContiguousBuffer(&Buffer);
70 Если (FAILED(Result))
72   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Failed to get contiguous buffer from audio sample (%ls)", *MfMedia::ResultToString(Result))
73   Возвращает false
77 Объявляет — BYTE* Bytes = NULL;
78 Объявляет — DWORD BufferSize = 0;
80 Объявляет — HRESULT Result = Buffer->Lock(&Bytes, NULL, &BufferSize);
82 Если (FAILED(Result))
84   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Failed to lock contiguous buffer from audio sample (%ls)", *MfMedia::ResultToString(Result))
85   Возвращает false
89 Если ((Bytes != NULL) && (BufferSize > 0))
91   Вызывает Data.Reset(BufferSize)
92   Вызывает Data.Append(Bytes, BufferSize)
95 Вызывает Buffer->Unlock()
98 Записывает в Duration значение (BufferSize * ETimespan::TicksPerSecond) / (NumChannels * SampleRate * BytesPerSample)
100 Возвращает true
```

<a id="sym-461280"></a>

## FMfMediaAudioSample::GetBuffer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 107 · function

```
const void * FMfMediaAudioSample::GetBuffer()
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Data.GetData()
```

<a id="sym-461281"></a>

## FMfMediaAudioSample::GetChannels

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 112 · function

```
uint32 FMfMediaAudioSample::GetChannels() const
```

AST · строки 112–115

```
114 Возвращает NumChannels
```

<a id="sym-461282"></a>

## FMfMediaAudioSample::GetDuration

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 117 · function

```
FTimespan FMfMediaAudioSample::GetDuration() const
```

AST · строки 117–120

```
119 Возвращает Duration
```

<a id="sym-461283"></a>

## FMfMediaAudioSample::GetFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 122 · function

```
EMediaAudioSampleFormat FMfMediaAudioSample::GetFormat() const
```

AST · строки 122–125

```
124 Возвращает EMediaAudioSampleFormat::Int16
```

<a id="sym-461284"></a>

## FMfMediaAudioSample::GetFrames

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 127 · function

```
uint32 FMfMediaAudioSample::GetFrames() const
```

AST · строки 127–130

```
129 Возвращает Data.Num() / (NumChannels * BytesPerSample)
```

<a id="sym-461285"></a>

## FMfMediaAudioSample::GetSampleRate

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 132 · function

```
uint32 FMfMediaAudioSample::GetSampleRate() const
```

AST · строки 132–135

```
134 Возвращает SampleRate
```

<a id="sym-461286"></a>

## FMfMediaAudioSample::GetTime

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaAudioSample.h, строка 137 · function

```
FMediaTimeStamp FMfMediaAudioSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-461287"></a>

## FMfMediaPlayer::FMfMediaPlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 27 · function

```
FMfMediaPlayer::FMfMediaPlayer(IMediaEventSink & InEventSink)
```

AST · строки 27–40

```
28 Инициализирует — : Characteristics(0) , CurrentDuration(FTimespan::Zero()) , CurrentRate(0.0f) , CurrentState(EMediaState::Closed) , CurrentStatus(EMediaStatus::None) , CurrentTime(FTimespan::Zero()) , EventSink(InEventSink) , PlaybackRestarted(true) , Samples(MakeShared<FMediaSamples, ESPMode::ThreadSafe>()) , ShouldLoop(false) , SourceReaderError(false) , Tracks(MakeShared<FMfMediaTracks, ESPMode::ThreadSafe>())
40 Пустое тело функции.
```

<a id="sym-461288"></a>

## FMfMediaPlayer::~FMfMediaPlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 43 · function

```
FMfMediaPlayer::~FMfMediaPlayer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Close()
```

<a id="sym-461289"></a>

## FMfMediaPlayer::Close

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 52 · function

```
void FMfMediaPlayer::Close()
```

AST · строки 52–95

```
54 Если (CurrentState == EMediaState::Closed)
56   Завершает вызов без значения
59 Если (SourceReader)
61   Вызывает SourceReader->Flush(MF_SOURCE_READER_ALL_STREAMS)
62   Вызывает SourceReader.Reset()
64 Вызывает SourceReaderCallback.Reset()
67 Если (MediaSource != NULL)
69   Вызывает MediaSource->Shutdown()
70   Записывает в MediaSource значение NULL
73 Вызывает Tracks->Shutdown()
75 Вызывает PresentationDescriptor.Reset()
76 Вызывает RateControl.Reset()
77 Вызывает RateSupport.Reset()
79 Записывает в Characteristics значение 0
80 Записывает в CurrentDuration значение FTimespan::Zero()
81 Записывает в CurrentRate значение 0.0f
82 Записывает в CurrentState значение EMediaState::Closed
83 Записывает в CurrentStatus значение EMediaStatus::None
84 Записывает в CurrentTime значение FTimespan::Zero()
85 Записывает в MediaUrl значение FString()
87 Записывает в PlaybackRestarted значение true
88 Записывает в SourceReaderError значение false
89 Вызывает ThinnedRates.Empty()
90 Вызывает UnthinnedRates.Empty()
93 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
94 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
```

<a id="sym-461290"></a>

## FMfMediaPlayer::GetCache

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 98 · function

```
IMediaCache & FMfMediaPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 98–101

```
100 Возвращает *this
```

<a id="sym-461291"></a>

## FMfMediaPlayer::GetControls

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 104 · function

```
IMediaControls & FMfMediaPlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 104–107

```
106 Возвращает *this
```

<a id="sym-461292"></a>

## FMfMediaPlayer::GetInfo

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 110 · function

```
FString FMfMediaPlayer::GetInfo() const
```

Возвращает результат Tracks->GetInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Tracks->GetInfo()
```

<a id="sym-461293"></a>

## FMfMediaPlayer::GetPlayerPluginGUID

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 116 · function

```
FGuid FMfMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 116–120

```
118 Объявляет — static FGuid PlayerPluginGUID(0x6a5bd063, 0xe0854163, 0x867e5978, 0xf3eaa9f2);
119 Возвращает PlayerPluginGUID
```

<a id="sym-461294"></a>

## FMfMediaPlayer::GetSamples

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 123 · function

```
IMediaSamples & FMfMediaPlayer::GetSamples()
```

Границы Ctags · строки 123–127

```
125 Вызывает check(Samples.IsValid())
126 Возвращает *Samples.Get()
126 Операция — ;
```

<a id="sym-461295"></a>

## FMfMediaPlayer::GetStats

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 130 · function

```
FString FMfMediaPlayer::GetStats() const
```

AST · строки 130–136

```
132 Объявляет — FString Result;
133 Вызывает Tracks->AppendStats(Result)
135 Возвращает Result
```

<a id="sym-461296"></a>

## FMfMediaPlayer::GetTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 139 · function

```
IMediaTracks & FMfMediaPlayer::GetTracks()
```

Границы Ctags · строки 139–142

```
141 Возвращает *Tracks
```

<a id="sym-461297"></a>

## FMfMediaPlayer::GetUrl

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 145 · function

```
FString FMfMediaPlayer::GetUrl() const
```

AST · строки 145–148

```
147 Возвращает MediaUrl
```

<a id="sym-461298"></a>

## FMfMediaPlayer::GetView

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 151 · function

```
IMediaView & FMfMediaPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 151–154

```
153 Возвращает *this
```

<a id="sym-461299"></a>

## FMfMediaPlayer::Open

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 157 · function

```
bool FMfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 157–169

```
159 Вызывает Close()
161 Если (Url.IsEmpty())
163   Возвращает false
166 Объявляет — const bool Precache = (Options != nullptr) ? Options->GetMediaOption("PrecacheFile", false) : false;
168 Возвращает InitializePlayer(nullptr, Url, Precache, PlayerOptions)
```

<a id="sym-461300"></a>

## FMfMediaPlayer::Open

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 172 · function

```
bool FMfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

Возвращает результат Open с аргументами Url, Options, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает Open(Url, Options, nullptr)
```

<a id="sym-461301"></a>

## FMfMediaPlayer::Open

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 178 · function

```
bool FMfMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions *)
```

AST · строки 178–195

```
180 Вызывает Close()
182 Если (Archive->TotalSize() == 0)
184   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Cannot open media from archive (archive is empty).", this)
185   Возвращает false
188 Если (OriginalUrl.IsEmpty())
190   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Cannot open media from archive (no original URL provided).", this)
191   Возвращает false
194 Возвращает InitializePlayer(Archive, OriginalUrl, false, nullptr)
```

<a id="sym-461302"></a>

## FMfMediaPlayer::TickAudio

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 198 · function

```
void FMfMediaPlayer::TickAudio()
```

AST · строки 198–204

```
200 Если (CurrentState == EMediaState::Playing)
202   Вызывает Tracks->TickAudio(CurrentRate, CurrentTime)
```

<a id="sym-461303"></a>

## FMfMediaPlayer::TickFetch

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 207 · function

```
void FMfMediaPlayer::TickFetch(FTimespan,FTimespan)
```

AST · строки 207–259

```
209 Объявляет — bool MediaSourceChanged = false;
210 Объявляет — bool TrackSelectionChanged = false;
212 Вызывает Tracks->GetFlags(MediaSourceChanged, TrackSelectionChanged)
214 Если (MediaSourceChanged)
216   Если (Tracks->IsInitialized())
218     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
220     Если (CurrentState == EMediaState::Preparing)
222       Записывает в CurrentDuration значение Tracks->GetDuration()
223       Записывает в MediaSource значение Tracks->GetMediaSource()
224       Записывает в SourceReader значение Tracks->GetSourceReader()
226       Вызывает UpdateCharacteristics()
228       Если (MediaSource.IsValid())
230         Записывает в CurrentState значение EMediaState::Stopped
231         Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
233       Иначе
235         Записывает в CurrentState значение EMediaState::Error
236         Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
240   Иначе
242     Записывает в CurrentState значение EMediaState::Error
243     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
247 Если (TrackSelectionChanged)
249   Если (CommitTime(CurrentTime))
251     Вызывает Tracks->Restart()
255 Если (MediaSourceChanged || TrackSelectionChanged)
257   Вызывает Tracks->ClearFlags()
```

<a id="sym-461304"></a>

## FMfMediaPlayer::TickInput

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 262 · function

```
void FMfMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 262–329

```
264 Если (CurrentDuration == FTimespan::Zero())
266   Завершает вызов без значения
269 Если ((CurrentState != EMediaState::Paused) && (CurrentState != EMediaState::Playing))
271   Завершает вызов без значения
274 Если (SourceReaderError)
276   Записывает в CurrentState значение EMediaState::Error
278   Завершает вызов без значения
282 Если (PlaybackRestarted)
284   Записывает в PlaybackRestarted значение false
286 Иначе
288   Обновляет CurrentTime операцией += с DeltaTime * CurrentRate
292 Если ((CurrentTime >= CurrentDuration) || (CurrentTime < FTimespan::Zero()))
294   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackEndReached)
296   Если (ShouldLoop)
298     Если (CurrentRate > 0.0f)
300       Записывает в CurrentTime значение FTimespan::Zero()
302     Иначе
304       Записывает в CurrentTime значение CurrentDuration - FTimespan(1)
307     Записывает в PlaybackRestarted значение true
309   Иначе
311     Записывает в CurrentRate значение 0.0f
312     Записывает в CurrentState значение EMediaState::Stopped
313     Записывает в CurrentTime значение FTimespan::Zero()
315     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
318   Если (CommitTime(CurrentTime))
320     Вызывает Tracks->Restart()
325 Если ((CurrentState == EMediaState::Paused) || (CurrentState == EMediaState::Playing))
327   Вызывает Tracks->TickInput(CurrentRate, CurrentTime)
```

<a id="sym-461305"></a>

## FMfMediaPlayer::CommitTime

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 335 · function

```
bool FMfMediaPlayer::CommitTime(FTimespan Time)
```

AST · строки 335–367

```
337 Если (SourceReader == NULL)
339   Возвращает false
343 Объявляет — PROPVARIANT Position;
345 Если (Time >= FTimespan::Zero())
347   Записывает в Position.vt значение VT_I8
348   Записывает в Position.hVal.QuadPart значение Time.GetTicks()
350 Иначе
352   Вызывает ::PropVariantInit(&Position)
355 Объявляет — const HRESULT Result = SourceReader->SetCurrentPosition(GUID_NULL, Position);
357 Если (FAILED(Result))
359   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Failed to set source reader position to %ls: %ls", this, *Time.ToString(), *MfMedia::ResultToString(Result))
360   Возвращает false
363 Записывает в CurrentTime значение Time
364 Вызывает Tracks->Restart()
366 Возвращает true
```

<a id="sym-461306"></a>

## FMfMediaPlayer::InitializePlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 370 · function

```
bool FMfMediaPlayer::InitializePlayer(const TSharedPtr<FArchive,ESPMode::ThreadSafe> & Archive,const FString & Url,bool Precache,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 370–405

```
372 Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Player %p: Initializing %ls (archive = %ls, precache = %ls)", this, *Url, Archive.IsValid() ? TEXT("yes") : TEXT("no"), Precache ? TEXT("yes") : TEXT("no"))
374 Записывает в CurrentState значение EMediaState::Preparing
376 Записывает в MediaUrl значение Url
377 Записывает в SourceReaderCallback значение new FMfMediaSourceReaderCallback(*this)
379 Объявляет — FMediaPlayerOptions LocalPlayerOptions;
380 Если (PlayerOptions)
382   Записывает в LocalPlayerOptions значение *PlayerOptions
386 Объявляет — const EAsyncExecution Execution = Precache ? EAsyncExecution::Thread : EAsyncExecution::ThreadPool;
388 Вызывает Async(Execution, [ Archive, Url, Precache, LocalPlayerOptions, Callback = TComPtr<FMfMediaSourceReaderCallback>(SourceReaderCallback), SamplesPtr = TWeakPtr<FMediaSamples, ESPMode::ThreadSafe>(Samples), TracksPtr = TWeakPtr<FMfMediaTracks, ESPMode::ThreadSafe>(Tracks)]() { TSharedPtr<FMediaSamples, ESPMode::ThreadSafe> PinnedSamples = SamplesPtr.Pin(); TSharedPtr<FMfMediaTracks, ESPMode::ThreadSafe> PinnedTracks= TracksPtr.Pin(); if (PinnedSamples.IsValid() && PinnedTracks.IsValid()) { TComPtr<IMFMediaSource> MediaSourcePtr = MfMedia::ResolveMediaSource(Archive, Url, Precache); PinnedTracks->Initialize(MediaSourcePtr, Callback, PinnedSamples.ToSharedRef(), &LocalPlayerOptions); } })
404 Возвращает true
```

<a id="sym-461307"></a>

## FMfMediaPlayer::InitializePlayer::__anon3759d6600102

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 393 · function

```
FMfMediaPlayer::InitializePlayer::__anon3759d6600102()
```

Лямбда AST · строки 393–402

```
388 Захват лямбды — [ Archive, Url, Precache, LocalPlayerOptions, Callback = TComPtr<FMfMediaSourceReaderCallback>(SourceReaderCallback), SamplesPtr = TWeakPtr<FMediaSamples, ESPMode::ThreadSafe>(Samples), TracksPtr = TWeakPtr<FMfMediaTracks, ESPMode::ThreadSafe>(Tracks)]
394 Объявляет — TSharedPtr<FMediaSamples, ESPMode::ThreadSafe> PinnedSamples = SamplesPtr.Pin();
395 Объявляет — TSharedPtr<FMfMediaTracks, ESPMode::ThreadSafe> PinnedTracks= TracksPtr.Pin();
397 Если (PinnedSamples.IsValid() && PinnedTracks.IsValid())
399   Объявляет — TComPtr<IMFMediaSource> MediaSourcePtr = MfMedia::ResolveMediaSource(Archive, Url, Precache);
400   Вызывает PinnedTracks->Initialize(MediaSourcePtr, Callback, PinnedSamples.ToSharedRef(), &LocalPlayerOptions)
```

<a id="sym-461308"></a>

## FMfMediaPlayer::UpdateCharacteristics

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 408 · function

```
void FMfMediaPlayer::UpdateCharacteristics()
```

AST · строки 408–487

```
411 Записывает в Characteristics значение 0u
413 Вызывает RateControl.Reset()
414 Вызывает RateSupport.Reset()
416 Вызывает ThinnedRates.Empty()
417 Вызывает UnthinnedRates.Empty()
419 Если (!MediaSource.IsValid())
421   Завершает вызов без значения
425 Объявляет — HRESULT Result = MediaSource->GetCharacteristics(&Characteristics);
427 Если (FAILED(Result))
429   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Failed to get media source characteristics: %ls", this, *MfMedia::ResultToString(Result))
433 Объявляет — TComPtr<IMFGetService> GetService;
435 Записывает в Result значение MediaSource->QueryInterface(IID_PPV_ARGS(&GetService))
437 Если (FAILED(Result))
439   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Failed to query service interface: %ls", this, *MfMedia::ResultToString(Result))
440   Завершает вызов без значения
444 Записывает в Result значение GetService->GetService(MF_RATE_CONTROL_SERVICE, IID_PPV_ARGS(&RateControl))
446 Если (FAILED(Result))
448   Вызывает UE_LOGF(LogMfMedia, Log, "Rate control service unavailable: %ls", *MfMedia::ResultToString(Result))
450 Иначе
452   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Rate control ready", this)
455 Записывает в Result значение GetService->GetService(MF_RATE_CONTROL_SERVICE, IID_PPV_ARGS(&RateSupport))
457 Если (FAILED(Result))
459   Вызывает UE_LOGF(LogMfMedia, Log, "Rate support service unavailable: %ls", *MfMedia::ResultToString(Result))
461 Иначе
463   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Rate support ready", this)
467 Если (RateSupport.IsValid())
472   Объявляет — float MaxRate = 0.0f;
473   Объявляет — float MinRate = 0.0f;
475   Если (SUCCEEDED(RateSupport->GetSlowestRate(MFRATE_FORWARD, TRUE, &MinRate)) && SUCCEEDED(RateSupport->GetFastestRate(MFRATE_FORWARD, TRUE, &MaxRate)))
478     Вызывает ThinnedRates.Add(TRange<float>::Inclusive(MinRate, MaxRate))
481   Если (SUCCEEDED(RateSupport->GetSlowestRate(MFRATE_FORWARD, FALSE, &MinRate)) && SUCCEEDED(RateSupport->GetFastestRate(MFRATE_FORWARD, FALSE, &MaxRate)))
484     Вызывает UnthinnedRates.Add(TRange<float>::Inclusive(MinRate, MaxRate))
```

<a id="sym-461309"></a>

## FMfMediaPlayer::CanControl

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 493 · function

```
bool FMfMediaPlayer::CanControl(EMediaControl Control) const
```

AST · строки 493–521

```
495 Если (SourceReader == NULL)
497   Возвращает false
500 Если (Control == EMediaControl::Pause)
502   Возвращает ((CurrentState == EMediaState::Playing) && ((Characteristics & MFMEDIASOURCE_CAN_PAUSE) != 0))
505 Если (Control == EMediaControl::Resume)
507   Возвращает ((CurrentState != EMediaState::Playing) && ThinnedRates.Contains(1.0f))
510 Если (Control == EMediaControl::Scrub)
512   Возвращает (((Characteristics & MFMEDIASOURCE_HAS_SLOW_SEEK) == 0) && (ThinnedRates.Contains(0.0f)))
515 Если (Control == EMediaControl::Seek)
517   Возвращает (((Characteristics & MFMEDIASOURCE_CAN_SEEK) != 0) && (CurrentDuration > FTimespan::Zero()))
520 Возвращает false
```

<a id="sym-461310"></a>

## FMfMediaPlayer::GetDuration

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 524 · function

```
FTimespan FMfMediaPlayer::GetDuration() const
```

AST · строки 524–527

```
526 Возвращает CurrentDuration
```

<a id="sym-461311"></a>

## FMfMediaPlayer::GetRate

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 530 · function

```
float FMfMediaPlayer::GetRate() const
```

AST · строки 530–533

```
532 Возвращает CurrentRate
```

<a id="sym-461312"></a>

## FMfMediaPlayer::GetState

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 536 · function

```
EMediaState FMfMediaPlayer::GetState() const
```

AST · строки 536–539

```
538 Возвращает CurrentState
```

<a id="sym-461313"></a>

## FMfMediaPlayer::GetStatus

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 542 · function

```
EMediaStatus FMfMediaPlayer::GetStatus() const
```

AST · строки 542–545

```
544 Возвращает CurrentStatus
```

<a id="sym-461314"></a>

## FMfMediaPlayer::GetSupportedRates

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 548 · function

```
TRangeSet<float> FMfMediaPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

AST · строки 548–551

```
550 Возвращает (Thinning == EMediaRateThinning::Thinned) ? ThinnedRates : UnthinnedRates
```

<a id="sym-461315"></a>

## FMfMediaPlayer::GetTime

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 554 · function

```
FTimespan FMfMediaPlayer::GetTime() const
```

AST · строки 554–557

```
556 Возвращает CurrentTime
```

<a id="sym-461316"></a>

## FMfMediaPlayer::IsLooping

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 560 · function

```
bool FMfMediaPlayer::IsLooping() const
```

AST · строки 560–563

```
562 Возвращает ShouldLoop
```

<a id="sym-461317"></a>

## FMfMediaPlayer::Seek

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 566 · function

```
bool FMfMediaPlayer::Seek(const FTimespan & Time)
```

AST · строки 566–596

```
568 Если (SourceReader == NULL)
570   Возвращает false
574 Если ((CurrentState == EMediaState::Closed) || (CurrentState == EMediaState::Error))
576   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Cannot seek while closed or in error state", this)
577   Возвращает false
580 Если ((Time < FTimespan::Zero()) || (Time > CurrentDuration))
582   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Invalid seek time %ls (media duration is %ls)", this, *Time.ToString(), *CurrentDuration.ToString())
583   Возвращает false
586 Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Seeking to %ls", this, *Time.ToString())
588 Если (!CommitTime(Time))
590   Возвращает false
593 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::SeekCompleted)
595 Возвращает true
```

<a id="sym-461318"></a>

## FMfMediaPlayer::SetLooping

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 599 · function

```
bool FMfMediaPlayer::SetLooping(bool Looping)
```

AST · строки 599–604

```
601 Записывает в ShouldLoop значение Looping
603 Возвращает true
```

<a id="sym-461319"></a>

## FMfMediaPlayer::SetRate

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 607 · function

```
bool FMfMediaPlayer::SetRate(float Rate)
```

AST · строки 607–711

```
609 Если (SourceReader == NULL)
611   Возвращает false
614 Если (Rate == CurrentRate)
616   Возвращает true
619 Если (CurrentDuration == FTimespan::Zero())
621   Возвращает false
624 Объявляет — BOOL Thin;
627 Если (UnthinnedRates.Contains(Rate))
629   Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Setting rate from to %f to %f (unthinned)", this, CurrentRate, Rate)
630   Записывает в Thin значение FALSE
632 Иначе
632   Если (ThinnedRates.Contains(Rate))
634     Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Setting rate from to %f to %f (thinned)", this, CurrentRate, Rate)
635     Записывает в Thin значение TRUE
637   Иначе
639     Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: The rate %f is not supported", this, Rate)
640     Возвращает false
644 Если (RateControl != NULL)
646   Если (Rate <= 0.0f)
651     Объявляет — const HRESULT Result = RateControl->SetRate(FALSE, 0.0f);
653     Если (FAILED(Result))
655       Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Failed to commit rate change from %f to zero: %ls", this, CurrentRate, *MfMedia::ResultToString(Result))
656       Возвращает false
659   Иначе
659     Если (!ThinnedRates.IsEmpty())
664       Объявляет — const TCHAR* ThinnedString = Thin ? TEXT("thinned") : TEXT("unthinned");
665       Объявляет — const HRESULT Result = RateControl->SetRate(Thin, Rate);
667       Если (FAILED(Result))
669         Вызывает UE_LOGF(LogMfMedia, Verbose, "Player %p: Failed to commit rate change from %f to %f [%ls]: %ls", this, CurrentRate, Rate, ThinnedString, *MfMedia::ResultToString(Result))
670         Возвращает false
676 Если ((CurrentRate == 0.0f) && (Rate != 0.0f))
678   Если (CurrentState == EMediaState::Stopped)
680     Если (Rate < 0.0f)
682       Вызывает CommitTime(CurrentDuration - FTimespan(1))
685     Записывает в PlaybackRestarted значение true
686     Вызывает Tracks->Restart()
689   Записывает в CurrentRate значение Rate
690   Записывает в CurrentState значение EMediaState::Playing
692   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
694   Возвращает true
698 Если ((CurrentRate != 0.0f) && (Rate == 0.0f))
700   Записывает в CurrentRate значение Rate
701   Записывает в CurrentState значение EMediaState::Paused
703   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
705   Возвращает true
708 Записывает в CurrentRate значение Rate
710 Возвращает true
```

<a id="sym-461320"></a>

## FMfMediaPlayer::ReceiveSourceReaderEvent

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 717 · function

```
void FMfMediaPlayer::ReceiveSourceReaderEvent(MediaEventType Event)
```

AST · строки 717–747

```
719 Выбор ветви — switch (Event)
721   Ветка MEBufferingStarted
722     Обновляет CurrentStatus операцией |= с EMediaStatus::Buffering
723     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaBuffering)
724     Выходит из ближайшего цикла или switch — break;
726   Ветка MEBufferingStopped
727     Обновляет CurrentStatus операцией &= с ~EMediaStatus::Buffering
728     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaBufferingComplete)
729     Выходит из ближайшего цикла или switch — break;
731   Ветка MEConnectEnd
732     Обновляет CurrentStatus операцией &= с ~EMediaStatus::Connecting
733     Выходит из ближайшего цикла или switch — break;
735   Ветка MEConnectStart
736     Обновляет CurrentStatus операцией |= с EMediaStatus::Connecting
737     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
738     Выходит из ближайшего цикла или switch — break;
740   Ветка MESourceCharacteristicsChanged
741     Вызывает UpdateCharacteristics()
742     Выходит из ближайшего цикла или switch — break;
744   Ветка default
745     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-461321"></a>

## FMfMediaPlayer::ReceiveSourceReaderFlush

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 750 · function

```
void FMfMediaPlayer::ReceiveSourceReaderFlush()
```

AST · строки 750–766

```
752 Если (IsInGameThread() || IsInSlateThread())
754   Вызывает Samples->FlushSamples()
756 Иначе
758   Объявляет — TWeakPtr<FMediaSamples, ESPMode::ThreadSafe> WeakSamples(Samples);
759   Вызывает Async(EAsyncExecution::TaskGraphMainThread, [WeakSamples]() { if (auto PinnedSamples = WeakSamples.Pin()) { PinnedSamples->FlushSamples(); } })
```

<a id="sym-461322"></a>

## FMfMediaPlayer::ReceiveSourceReaderFlush::__anon3759d6600202

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 759 · function

```
FMfMediaPlayer::ReceiveSourceReaderFlush::__anon3759d6600202()
```

Лямбда AST · строки 759–764

```
759 Захват лямбды — [WeakSamples]
760 Если (auto PinnedSamples = WeakSamples.Pin())
762   Вызывает PinnedSamples->FlushSamples()
```

<a id="sym-461323"></a>

## FMfMediaPlayer::ReceiveSourceReaderSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.cpp, строка 769 · function

```
void FMfMediaPlayer::ReceiveSourceReaderSample(IMFSample * Sample,HRESULT Status,DWORD StreamFlags,DWORD StreamIndex,FTimespan Time)
```

AST · строки 769–777

```
771 Если ((StreamFlags & MF_SOURCE_READERF_ERROR) != 0)
773   Записывает в SourceReaderError значение true
776 Вызывает Tracks->ProcessSample(Sample, Status, StreamFlags, StreamIndex, Time)
```

<a id="sym-461324"></a>

## FMfMediaPlayer::FMfMediaPlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 47 · prototype

```
FMfMediaPlayer::FMfMediaPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0462.md#sym-461287)

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
```

<a id="sym-461325"></a>

## FMfMediaPlayer::~FMfMediaPlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 50 · prototype

```
FMfMediaPlayer::~FMfMediaPlayer()
```

[Разбор связанной реализации](symbols-0462.md#sym-461288)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-461326"></a>

## FMfMediaPlayer::Close

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 56 · prototype

```
void FMfMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0462.md#sym-461289)

<a id="sym-461327"></a>

## FMfMediaPlayer::GetCache

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 57 · prototype

```
IMediaCache & FMfMediaPlayer::GetCache()
```

[Разбор связанной реализации](symbols-0462.md#sym-461290)

<a id="sym-461328"></a>

## FMfMediaPlayer::GetControls

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 58 · prototype

```
IMediaControls & FMfMediaPlayer::GetControls()
```

[Разбор связанной реализации](symbols-0462.md#sym-461291)

<a id="sym-461329"></a>

## FMfMediaPlayer::GetInfo

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 59 · prototype

```
FString FMfMediaPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461292)

<a id="sym-461330"></a>

## FMfMediaPlayer::GetPlayerPluginGUID

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 60 · prototype

```
FGuid FMfMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461293)

<a id="sym-461331"></a>

## FMfMediaPlayer::GetSamples

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 61 · prototype

```
IMediaSamples & FMfMediaPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0462.md#sym-461294)

<a id="sym-461332"></a>

## FMfMediaPlayer::GetStats

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 62 · prototype

```
FString FMfMediaPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461295)

<a id="sym-461333"></a>

## FMfMediaPlayer::GetTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 63 · prototype

```
IMediaTracks & FMfMediaPlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0462.md#sym-461296)

<a id="sym-461334"></a>

## FMfMediaPlayer::GetUrl

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 64 · prototype

```
FString FMfMediaPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461297)

<a id="sym-461335"></a>

## FMfMediaPlayer::GetView

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 65 · prototype

```
IMediaView & FMfMediaPlayer::GetView()
```

[Разбор связанной реализации](symbols-0462.md#sym-461298)

<a id="sym-461336"></a>

## FMfMediaPlayer::Open

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 66 · prototype

```
bool FMfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0462.md#sym-461300)

<a id="sym-461337"></a>

## FMfMediaPlayer::Open

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 67 · prototype

```
bool FMfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0462.md#sym-461299)

<a id="sym-461338"></a>

## FMfMediaPlayer::Open

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 68 · prototype

```
bool FMfMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0462.md#sym-461301)

<a id="sym-461339"></a>

## FMfMediaPlayer::TickAudio

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 69 · prototype

```
void FMfMediaPlayer::TickAudio()
```

[Разбор связанной реализации](symbols-0462.md#sym-461302)

<a id="sym-461340"></a>

## FMfMediaPlayer::TickFetch

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 70 · prototype

```
void FMfMediaPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0462.md#sym-461303)

<a id="sym-461341"></a>

## FMfMediaPlayer::TickInput

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 71 · prototype

```
void FMfMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0462.md#sym-461304)

<a id="sym-461342"></a>

## FMfMediaPlayer::CommitTime

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 80 · prototype

```
bool FMfMediaPlayer::CommitTime(FTimespan Time)
```

[Разбор связанной реализации](symbols-0462.md#sym-461305)

Комментарий исходника

```
Commit the specified play position.

@param Time The play position to commit.
```

<a id="sym-461343"></a>

## FMfMediaPlayer::InitializePlayer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 90 · prototype

```
bool FMfMediaPlayer::InitializePlayer(const TSharedPtr<FArchive,ESPMode::ThreadSafe> & Archive,const FString & Url,bool Precache,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0462.md#sym-461306)

Комментарий исходника

```
Initialize the native AvPlayer instance.

@param Archive The archive being used as a media source (optional).
@param Url The media URL being opened.
@param Precache Whether to precache media into RAM if InURL is a local file.
@return true on success, false otherwise.
```

<a id="sym-461344"></a>

## FMfMediaPlayer::UpdateCharacteristics

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 93 · prototype

```
void FMfMediaPlayer::UpdateCharacteristics()
```

[Разбор связанной реализации](symbols-0462.md#sym-461308)

Комментарий исходника

```
Get the latest characteristics from the current media source.
```

<a id="sym-461345"></a>

## FMfMediaPlayer::CanControl

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 99 · prototype

```
bool FMfMediaPlayer::CanControl(EMediaControl Control) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461309)

<a id="sym-461346"></a>

## FMfMediaPlayer::GetDuration

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 100 · prototype

```
FTimespan FMfMediaPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461310)

<a id="sym-461347"></a>

## FMfMediaPlayer::GetRate

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 101 · prototype

```
float FMfMediaPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461311)

<a id="sym-461348"></a>

## FMfMediaPlayer::GetState

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 102 · prototype

```
EMediaState FMfMediaPlayer::GetState() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461312)

<a id="sym-461349"></a>

## FMfMediaPlayer::GetStatus

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 103 · prototype

```
EMediaStatus FMfMediaPlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461313)

<a id="sym-461350"></a>

## FMfMediaPlayer::GetSupportedRates

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 104 · prototype

```
TRangeSet<float> FMfMediaPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461314)

<a id="sym-461351"></a>

## FMfMediaPlayer::GetTime

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 105 · prototype

```
FTimespan FMfMediaPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461315)

<a id="sym-461352"></a>

## FMfMediaPlayer::IsLooping

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 106 · prototype

```
bool FMfMediaPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461316)

<a id="sym-461353"></a>

## FMfMediaPlayer::Seek

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 107 · prototype

```
bool FMfMediaPlayer::Seek(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-0462.md#sym-461317)

<a id="sym-461354"></a>

## FMfMediaPlayer::SetLooping

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 108 · prototype

```
bool FMfMediaPlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-0462.md#sym-461318)

<a id="sym-461355"></a>

## FMfMediaPlayer::SetRate

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 109 · prototype

```
bool FMfMediaPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0462.md#sym-461319)

<a id="sym-461356"></a>

## FMfMediaPlayer::ReceiveSourceReaderEvent

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 115 · prototype

```
void FMfMediaPlayer::ReceiveSourceReaderEvent(MediaEventType Event)
```

[Разбор связанной реализации](symbols-0462.md#sym-461320)

<a id="sym-461357"></a>

## FMfMediaPlayer::ReceiveSourceReaderFlush

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 116 · prototype

```
void FMfMediaPlayer::ReceiveSourceReaderFlush()
```

[Разбор связанной реализации](symbols-0462.md#sym-461321)

<a id="sym-461358"></a>

## FMfMediaPlayer::ReceiveSourceReaderSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaPlayer.h, строка 117 · prototype

```
void FMfMediaPlayer::ReceiveSourceReaderSample(IMFSample * Sample,HRESULT Status,DWORD StreamFlags,DWORD StreamIndex,FTimespan Time)
```

[Разбор связанной реализации](symbols-0462.md#sym-461323)

<a id="sym-461359"></a>

## FMfMediaSample::FMfMediaSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaSample.h, строка 15 · function

```
FMfMediaSample::FMfMediaSample()
```

AST · строки 15–18

```
16 Инициализирует — : Duration(FTimespan::Zero()) , Time(FTimespan::Zero())
18 Пустое тело функции.
```

<a id="sym-461360"></a>

## FMfMediaSample::InitializeSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaSample.h, строка 28 · function

```
bool FMfMediaSample::InitializeSample(IMFSample & InSample)
```

AST · строки 28–70

```
32 Объявляет — LONGLONG SampleDuration = 0;
33 Объявляет — HRESULT Result = InSample.GetSampleDuration(&SampleDuration);
35 Если (FAILED(Result))
37   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Failed to get sample duration from media sample (%ls)", *MfMedia::ResultToString(Result))
38   Возвращает false
41 Записывает в Duration значение FTimespan(SampleDuration)
46 Объявляет — HRESULT Result = InSample.GetSampleFlags(&Flags);
48 Если (FAILED(Result))
50   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Failed to get sample flags from media sample (%ls)", *MfMedia::ResultToString(Result))
51   Возвращает false
57 Объявляет — LONGLONG SampleTime = 0;
58 Объявляет — HRESULT Result = InSample.GetSampleTime(&SampleTime);
60 Если (FAILED(Result))
62   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Failed to get sample time from media sample (%ls)", *MfMedia::ResultToString(Result))
63   Возвращает false
66 Записывает в Time значение FTimespan(SampleTime)
69 Возвращает true
```

<a id="sym-461361"></a>

## FMfMediaTextureSample::FMfMediaTextureSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 31 · function

```
FMfMediaTextureSample::FMfMediaTextureSample()
```

AST · строки 31–36

```
32 Инициализирует — : Dim(FIntPoint::ZeroValue) , OutputDim(FIntPoint::ZeroValue) , SampleFormat(EMediaTextureSampleFormat::Undefined) , Stride(0)
36 Пустое тело функции.
```

<a id="sym-461362"></a>

## FMfMediaTextureSample::~FMfMediaTextureSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 39 · prototype

```
FMfMediaTextureSample::~FMfMediaTextureSample()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461363"></a>

## FMfMediaTextureSample::Initialize

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 51 · function

```
bool FMfMediaTextureSample::Initialize(IMFMediaType & InMediaType,IMFSample & InSample,const FIntPoint & InBufferDim,uint32 InBufferStride,const FIntPoint & InOutputDim,bool InSlow)
```

AST · строки 51–152

```
53 Если (!InitializeSample(InSample))
55   Возвращает false
59 Объявляет — GUID MajorType;
61 Если (FAILED(InMediaType.GetGUID(MF_MT_MAJOR_TYPE, &MajorType)) || (MajorType != MFMediaType_Video))
63   Возвращает false
66 Если (FAILED(InMediaType.GetGUID(MF_MT_SUBTYPE, &SubType)))
68   Возвращает false
72 Объявляет — MFVideoInterlaceMode InterlaceMode = (MFVideoInterlaceMode)MFGetAttributeUINT32(&InMediaType, MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive);
74 Если ((InterlaceMode != MFVideoInterlace_Progressive) && (InterlaceMode != MFVideoInterlace_MixedInterlaceOrProgressive))
77   Возвращает false
80 Ветка препроцессора — #if 0
82   Объявляет — FIntPoint FrameSize;
84   Если (FAILED(::MFGetAttributeSize(&InMediaType, MF_MT_FRAME_SIZE, (UINT32*)&FrameSize.X, (UINT32*)&FrameSize.Y)) || (FrameSize.GetMin() == 0))
86     Возвращает false
91 Если ((SubType == MFVideoFormat_RGB24) || (SubType == MFVideoFormat_RGB32))
93   Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBMP
95 Иначе
95   Если (SubType == MFVideoFormat_AYUV)
97     Записывает в SampleFormat значение EMediaTextureSampleFormat::CharAYUV
99   Иначе
99     Если (SubType == MFVideoFormat_UYVY)
101       Записывает в SampleFormat значение EMediaTextureSampleFormat::CharUYVY
103     Иначе
103       Если (SubType == MFVideoFormat_YUY2)
105         Записывает в SampleFormat значение EMediaTextureSampleFormat::CharYUY2
107       Иначе
107         Если (SubType == MFVideoFormat_YVYU)
109           Записывает в SampleFormat значение EMediaTextureSampleFormat::CharYVYU
111         Иначе
111           Если (SubType == MFVideoFormat_NV12)
113             Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
115           Иначе
117             Возвращает false
120 Записывает в OutputDim значение InOutputDim
122 Ветка препроцессора — #if 0
124   Если (SampleFormat == EMediaTextureSampleFormat::CharNV12)
126     Записывает в Dim значение FIntPoint(FrameSize.X, FrameSize.Y * 3 / 2)
127     Записывает в Stride значение Dim.X
129   Иначе
129     Если (SampleFormat == EMediaTextureSampleFormat::CharBMP)
131       Записывает в Dim значение FrameSize
132       Записывает в Stride значение FrameSize.X * 4
134     Иначе
136       Записывает в Dim значение FrameSize
137       Записывает в Stride значение FrameSize.X * 2
139   Ветка препроцессора — #else
140     Записывает в Dim значение InBufferDim
141     Записывает в Stride значение InBufferStride
144 Если (InSlow)
146   Возвращает InitializeBuffer(InSample)
149 Записывает в Sample значение &InSample
151 Возвращает true
```

<a id="sym-461364"></a>

## FMfMediaTextureSample::GetBuffer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 158 · function

```
const void * FMfMediaTextureSample::GetBuffer()
```

Возвращает результат Frame.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Frame.GetData()
```

<a id="sym-461365"></a>

## FMfMediaTextureSample::GetDim

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 163 · function

```
FIntPoint FMfMediaTextureSample::GetDim() const
```

AST · строки 163–166

```
165 Возвращает Dim
```

<a id="sym-461366"></a>

## FMfMediaTextureSample::GetDuration

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 168 · function

```
FTimespan FMfMediaTextureSample::GetDuration() const
```

AST · строки 168–171

```
170 Возвращает Duration
```

<a id="sym-461367"></a>

## FMfMediaTextureSample::GetFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 173 · function

```
EMediaTextureSampleFormat FMfMediaTextureSample::GetFormat() const
```

AST · строки 173–176

```
175 Возвращает SampleFormat
```

<a id="sym-461368"></a>

## FMfMediaTextureSample::GetOutputDim

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 178 · function

```
FIntPoint FMfMediaTextureSample::GetOutputDim() const
```

AST · строки 178–181

```
180 Возвращает OutputDim
```

<a id="sym-461369"></a>

## FMfMediaTextureSample::GetStride

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 183 · function

```
uint32 FMfMediaTextureSample::GetStride() const
```

AST · строки 183–186

```
185 Возвращает Stride
```

<a id="sym-461370"></a>

## FMfMediaTextureSample::GetTexture

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 189 · function

```
FRHITexture * FMfMediaTextureSample::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 189–192

```
191 Возвращает nullptr
```

<a id="sym-461371"></a>

## FMfMediaTextureSample::GetTime

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 195 · function

```
FMediaTimeStamp FMfMediaTextureSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-461372"></a>

## FMfMediaTextureSample::IsCacheable

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 200 · function

```
bool FMfMediaTextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–203

```
202 Возвращает true
```

<a id="sym-461373"></a>

## FMfMediaTextureSample::IsOutputSrgb

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 205 · function

```
bool FMfMediaTextureSample::IsOutputSrgb() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–208

```
207 Возвращает true
```

<a id="sym-461374"></a>

## FMfMediaTextureSample::InitializeBuffer

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTextureSample.h, строка 212 · function

```
bool FMfMediaTextureSample::InitializeBuffer(IMFSample & InSample)
```

AST · строки 212–299

```
214 Объявляет — DWORD NumBuffers;
216 Если (FAILED(InSample.GetBufferCount(&NumBuffers)) || (NumBuffers == 0))
218   Возвращает false
221 Объявляет — TComPtr<IMFMediaBuffer> Buffer;
223 Если (false)
225   Если (FAILED(InSample.GetBufferByIndex(0, &Buffer)))
227     Возвращает false
230 Иначе
232   Если (FAILED(InSample.ConvertToContiguousBuffer(&Buffer)))
234     Возвращает false
238 Объявляет — DWORD BufferSize = 0;
239 Объявляет — BYTE* Bytes = NULL;
240 Объявляет — LONG SampleStride = 0;
243 Объявляет — TComPtr<IMF2DBuffer> Buffer2D;
250 Если (FAILED(Buffer->Lock(&Bytes, NULL, &BufferSize)))
252   Возвращает false
256 Записывает в Dim.Y значение BufferSize / Stride
259 Если ((Bytes != NULL) && (BufferSize > 0))
261   Если (SubType == MFVideoFormat_RGB24)
263     Объявляет — int32 FrameSize = BufferSize * 4 / 3;
265     Вызывает Frame.Reset(FrameSize)
266     Вызывает Frame.AddUninitialized(FrameSize)
268     Объявляет — uint8* FrameData = Frame.GetData();
269     Объявляет — BYTE* PixelsEnd = Bytes + BufferSize;
271     Цикл с условием — while (Bytes < PixelsEnd)
273       Записывает в FrameData[3] значение 0
274       Записывает в FrameData[2] значение *Bytes++
275       Записывает в FrameData[1] значение *Bytes++
276       Записывает в FrameData[0] значение *Bytes++
278       Обновляет FrameData операцией += с 4
281   Иначе
283     Вызывает Frame.Reset(BufferSize)
284     Вызывает Frame.Append(Bytes, BufferSize)
289 Если (Buffer2D.IsValid())
291   Вызывает Buffer2D->Unlock2D()
293 Иначе
295   Вызывает Buffer->Unlock()
298 Возвращает true
```

<a id="sym-461375"></a>

## FMfMediaTracks::FMfMediaTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 39 · function

```
FMfMediaTracks::FMfMediaTracks()
```

AST · строки 39–56

```
40 Инициализирует — : AudioDone(true) , AudioSamplePending(false) , AudioSamplePool(new FMfMediaAudioSamplePool) , CaptionDone(true) , CaptionSamplePending(false) , LastAudioSampleTime(FTimespan::MinValue()) , LastCaptionSampleTime(FTimespan::MinValue()) , LastVideoSampleTime(FTimespan::MinValue()) , MediaSourceChanged(false) , SelectedAudioTrack(INDEX_NONE) , SelectedCaptionTrack(INDEX_NONE) , SelectedVideoTrack(INDEX_NONE) , SelectionChanged(false) , VideoDone(true) , VideoSamplePending(false) , VideoSamplePool(new FMfMediaTextureSamplePool)
56 Пустое тело функции.
```

<a id="sym-461376"></a>

## FMfMediaTracks::~FMfMediaTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 59 · function

```
FMfMediaTracks::~FMfMediaTracks()
```

AST · строки 59–68

```
61 Вызывает Shutdown()
63 Операция — delete AudioSamplePool
64 Записывает в AudioSamplePool значение nullptr
66 Операция — delete VideoSamplePool
67 Записывает в VideoSamplePool значение nullptr
```

<a id="sym-461377"></a>

## FMfMediaTracks::AppendStats

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 74 · function

```
void FMfMediaTracks::AppendStats(FString & OutStats) const
```

AST · строки 74–109

```
76 Объявляет — FScopeLock Lock(&CriticalSection);
79 Обновляет OutStats операцией += с TEXT("Audio Tracks\n")
81 Если (AudioTracks.Num() == 0)
83   Обновляет OutStats операцией += с TEXT("\tnone\n")
85 Иначе
87   Перебор — for (const FTrack& Track : AudioTracks)
89     Обновляет OutStats операцией += с FString::Printf(TEXT("\t%s\n"), *Track.DisplayName.ToString())
90     Обновляет OutStats операцией += с TEXT("\t\tNot implemented yet")
95 Обновляет OutStats операцией += с TEXT("Video Tracks\n")
97 Если (VideoTracks.Num() == 0)
99   Обновляет OutStats операцией += с TEXT("\tnone\n")
101 Иначе
103   Перебор — for (const FTrack& Track : VideoTracks)
105     Обновляет OutStats операцией += с FString::Printf(TEXT("\t%s\n"), *Track.DisplayName.ToString())
106     Обновляет OutStats операцией += с TEXT("\t\tNot implemented yet")
```

<a id="sym-461378"></a>

## FMfMediaTracks::ClearFlags

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 112 · function

```
void FMfMediaTracks::ClearFlags()
```

AST · строки 112–118

```
114 Объявляет — FScopeLock Lock(&CriticalSection);
116 Записывает в MediaSourceChanged значение false
117 Записывает в SelectionChanged значение false
```

<a id="sym-461379"></a>

## FMfMediaTracks::GetDuration

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 121 · function

```
FTimespan FMfMediaTracks::GetDuration() const
```

AST · строки 121–144

```
123 Объявляет — FScopeLock Lock(&CriticalSection);
125 Если (!SourceReader.IsValid())
127   Возвращает FTimespan::Zero()
130 Объявляет — PROPVARIANT DurationAttrib;
132 Объявляет — const HRESULT Result = SourceReader->GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE, MF_PD_DURATION, &DurationAttrib);
134 Если (FAILED(Result))
136   Возвращает FTimespan::Zero()
140 Объявляет — const int64 Duration = (DurationAttrib.vt == VT_UI8) ? (int64)DurationAttrib.uhVal.QuadPart : 0;
141 Вызывает ::PropVariantClear(&DurationAttrib)
143 Возвращает FTimespan(Duration)
```

<a id="sym-461380"></a>

## FMfMediaTracks::GetFlags

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 147 · function

```
void FMfMediaTracks::GetFlags(bool & OutMediaSourceChanged,bool & OutSelectionChanged) const
```

AST · строки 147–153

```
149 Объявляет — FScopeLock Lock(&CriticalSection);
151 Записывает в OutMediaSourceChanged значение MediaSourceChanged
152 Записывает в OutSelectionChanged значение SelectionChanged
```

<a id="sym-461381"></a>

## FMfMediaTracks::GetMediaSource

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 156 · function

```
IMFMediaSource * FMfMediaTracks::GetMediaSource()
```

AST · строки 156–160

```
158 Объявляет — FScopeLock Lock(&CriticalSection);
159 Возвращает MediaSource
```

<a id="sym-461382"></a>

## FMfMediaTracks::GetSourceReader

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 163 · function

```
IMFSourceReader * FMfMediaTracks::GetSourceReader()
```

AST · строки 163–167

```
165 Объявляет — FScopeLock Lock(&CriticalSection);
166 Возвращает SourceReader
```

<a id="sym-461383"></a>

## FMfMediaTracks::Initialize

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 170 · function

```
void FMfMediaTracks::Initialize(IMFMediaSource * InMediaSource,IMFSourceReaderCallback * InSourceReaderCallback,const TSharedRef<FMediaSamples,ESPMode::ThreadSafe> & InSamples,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 170–266

```
172 Вызывает Shutdown()
174 Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks: %p: Initializing tracks", this)
176 Объявляет — FScopeLock Lock(&CriticalSection);
178 Записывает в MediaSourceChanged значение true
180 Если (InMediaSource == NULL)
182   Завершает вызов без значения
186 Объявляет — TComPtr<IMFAttributes> Attributes;
188 Если (FAILED(MFCreateAttributes(&Attributes, 1)))
190   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to create source reader attributes", this)
191   Завершает вызов без значения
194 Если (FAILED(Attributes->SetUINT32(MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, TRUE)))
196   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to set one or more source reader attributes", this)
199 Ветка препроцессора — #if MFMEDIATRACKS_USE_DXVA
200   Если (FAILED(Attributes->SetUINT32(MF_SOURCE_READER_D3D_MANAGER, D3dDeviceManager)) || FAILED(Attributes->SetUINT32(MF_SOURCE_READER_DISABLE_DXVA, FALSE)))
203     Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to set DXVA source reader attributes", this)
207 Ветка препроцессора — #if MFMEDIATRACKS_USE_ASYNCREADER
208   Если (FAILED(Attributes->SetUnknown(MF_SOURCE_READER_ASYNC_CALLBACK, InSourceReaderCallback)))
210     Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to set async callback source reader attribute", this)
215 Объявляет — TComPtr<IMFSourceReader> NewSourceReader;
217 Объявляет — const HRESULT Result = ::MFCreateSourceReaderFromMediaSource(InMediaSource, Attributes, &NewSourceReader);
219 Если (FAILED(Result))
221   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to create source reader: %ls", this, *MfMedia::ResultToString(Result))
222   Завершает вызов без значения
227 Записывает в MediaSource значение InMediaSource
228 Записывает в Samples значение InSamples
229 Записывает в SourceReader значение NewSourceReader
232 Объявляет — int32 StreamIndex = 0;
234 Цикл с условием — while (AddStreamToTracks(StreamIndex, Info))
236   Обновляет Info операцией += с TEXT("\n")
237   Операция — ++StreamIndex
240 Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Found %i streams", this, StreamIndex)
243 Ветка препроцессора — #if MFMEDIATRACKS_HAS_PLATFORM_INITIALIZE
244   Вызывает PlatformInitialize()
248 Вызывает Algo::Reverse(AudioTracks)
249 Вызывает Algo::Reverse(CaptionTracks)
250 Вызывает Algo::Reverse(VideoTracks)
252 Если (PlayerOptions && PlayerOptions->TrackSelection == EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices)
255   Вызывает SelectTrack(EMediaTrackType::Audio, PlayerOptions->Tracks.Audio)
256   Вызывает SelectTrack(EMediaTrackType::Caption, PlayerOptions->Tracks.Caption)
257   Вызывает SelectTrack(EMediaTrackType::Video, PlayerOptions->Tracks.Video)
259 Иначе
262   Вызывает SelectTrack(EMediaTrackType::Audio, 0)
263   Вызывает SelectTrack(EMediaTrackType::Caption, INDEX_NONE)
264   Вызывает SelectTrack(EMediaTrackType::Video, 0)
```

<a id="sym-461384"></a>

## FMfMediaTracks::ProcessSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 269 · function

```
void FMfMediaTracks::ProcessSample(IMFSample * Sample,HRESULT Status,DWORD StreamFlags,DWORD StreamIndex,FTimespan Time)
```

AST · строки 269–416

```
271 Объявляет — FScopeLock Lock(&CriticalSection);
273 Если (!Samples.IsValid() || FAILED(Status))
275   Завершает вызов без значения
278 Если ((StreamFlags & MF_SOURCE_READERF_NATIVEMEDIATYPECHANGED) != 0)
284 Если (SelectedAudioTrack != INDEX_NONE)
286   Объявляет — const FTrack& Track = AudioTracks[SelectedAudioTrack];
288   Если (Track.StreamIndex == StreamIndex)
290     Если (Samples->NumAudioSamples() >= FMediaPlayerQueueDepths::MaxAudioSinkDepth)
292       Завершает вызов без значения
295     Если (((StreamFlags & MF_SOURCE_READERF_ENDOFSTREAM) != 0) || ((StreamFlags & MF_SOURCE_READERF_ERROR) != 0))
297       Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Audio done", this)
299       Записывает в AudioDone значение true
302     Если ((Track.SelectedFormat != INDEX_NONE) && (Sample != NULL))
304       Объявляет — const FFormat& Format = Track.Formats[Track.SelectedFormat];
305       Вызывает check(Format.OutputType.IsValid())
307       Объявляет — const TSharedRef<FMfMediaAudioSample, ESPMode::ThreadSafe> AudioSample = AudioSamplePool->AcquireShared();
309       Если (AudioSample->Initialize(*Format.OutputType, *Sample, Format.Audio.NumChannels, Format.Audio.SampleRate))
311         Вызывает Samples->AddAudio(AudioSample)
312         Записывает в LastAudioSampleTime значение AudioSample->GetTime().Time
314         Ветка препроцессора — #if MFMEDIATRACKS_TRACE_SAMPLES
315           Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Audio sample processed: %ls", this, *LastAudioSampleTime.ToString())
320     Записывает в AudioSamplePending значение false
321     Вызывает UpdateAudio()
323     Завершает вызов без значения
328 Если (SelectedCaptionTrack != INDEX_NONE)
330   Объявляет — const FTrack& Track = CaptionTracks[SelectedCaptionTrack];
332   Если (Track.StreamIndex == StreamIndex)
334     Если (Samples->NumCaptionSamples() >= FMediaPlayerQueueDepths::MaxCaptionSinkDepth)
336       Завершает вызов без значения
339     Если (((StreamFlags & MF_SOURCE_READERF_ENDOFSTREAM) != 0) || ((StreamFlags & MF_SOURCE_READERF_ERROR) != 0))
341       Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Caption done", this)
343       Записывает в CaptionDone значение true
346     Если ((Track.SelectedFormat != INDEX_NONE) && (Sample != NULL))
348       Объявляет — const FFormat& Format = Track.Formats[Track.SelectedFormat];
349       Вызывает check(Format.OutputType.IsValid())
358       Объявляет — LONGLONG SampleTime = 0;
359       Вызывает Sample->GetSampleTime(&SampleTime)
360       Записывает в LastCaptionSampleTime значение FTimespan(SampleTime)
362       Ветка препроцессора — #if MFMEDIATRACKS_TRACE_SAMPLES
363         Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Caption sample processed: %ls", this, *LastCaptionSampleTime.ToString())
368     Записывает в CaptionSamplePending значение false
369     Вызывает UpdateCaptions()
374 Если (SelectedVideoTrack != INDEX_NONE)
376   Объявляет — const FTrack& Track = VideoTracks[SelectedVideoTrack];
378   Если (Track.StreamIndex == StreamIndex)
380     Если (Samples->NumVideoSamples() >= FMediaPlayerQueueDepths::MaxVideoSinkDepth)
382       Завершает вызов без значения
385     Если (((StreamFlags & MF_SOURCE_READERF_ENDOFSTREAM) != 0) || ((StreamFlags & MF_SOURCE_READERF_ERROR) != 0))
387       Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Video done", this)
389       Записывает в VideoDone значение true
392     Если ((Track.SelectedFormat != INDEX_NONE) && (Sample != NULL))
394       Объявляет — const FFormat& Format = Track.Formats[Track.SelectedFormat];
395       Вызывает check(Format.OutputType.IsValid())
397       Объявляет — const TSharedRef<FMfMediaTextureSample, ESPMode::ThreadSafe> VideoSample = VideoSamplePool->AcquireShared();
399       Если (VideoSample->Initialize(*Format.OutputType, *Sample, Format.Video.BufferDim, Format.Video.BufferStride, Format.Video.OutputDim, true))
401         Вызывает Samples->AddVideo(VideoSample)
402         Записывает в LastVideoSampleTime значение VideoSample->GetTime().Time
404         Ветка препроцессора — #if MFMEDIATRACKS_TRACE_SAMPLES
405           Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Video sample processed: %ls", this, *LastVideoSampleTime.ToString())
410     Записывает в VideoSamplePending значение false
411     Вызывает UpdateVideo()
413     Завершает вызов без значения
```

<a id="sym-461385"></a>

## FMfMediaTracks::Restart

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 419 · function

```
void FMfMediaTracks::Restart()
```

AST · строки 419–445

```
421 Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Restarting sample processing", this)
423 Объявляет — FScopeLock Lock(&CriticalSection);
425 Если (SourceReader.IsValid())
430 Записывает в AudioDone значение (AudioTracks.Num() == 0)
431 Записывает в CaptionDone значение (CaptionTracks.Num() == 0)
432 Записывает в VideoDone значение (VideoTracks.Num() == 0)
434 Записывает в AudioSampleRange значение TRange<FTimespan>::Empty()
435 Записывает в CaptionSampleRange значение TRange<FTimespan>::Empty()
436 Записывает в VideoSampleRange значение TRange<FTimespan>::Empty()
438 Записывает в AudioSamplePending значение false
439 Записывает в CaptionSamplePending значение false
440 Записывает в VideoSamplePending значение false
442 Записывает в LastAudioSampleTime значение FTimespan::MinValue()
443 Записывает в LastCaptionSampleTime значение FTimespan::MinValue()
444 Записывает в LastVideoSampleTime значение FTimespan::MinValue()
```

<a id="sym-461386"></a>

## FMfMediaTracks::Shutdown

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 448 · function

```
void FMfMediaTracks::Shutdown()
```

AST · строки 448–479

```
450 Объявляет — FScopeLock Lock(&CriticalSection);
452 Вызывает AudioSamplePool->Reset()
453 Вызывает VideoSamplePool->Reset()
455 Записывает в SelectedAudioTrack значение INDEX_NONE
456 Записывает в SelectedCaptionTrack значение INDEX_NONE
457 Записывает в SelectedVideoTrack значение INDEX_NONE
459 Вызывает AudioTracks.Empty()
460 Вызывает CaptionTracks.Empty()
461 Вызывает VideoTracks.Empty()
463 Вызывает Info.Empty()
465 Если (MediaSource != NULL)
467   Вызывает MediaSource->Shutdown()
468   Записывает в MediaSource значение NULL
471 Записывает в AudioDone значение true
472 Записывает в CaptionDone значение true
473 Записывает в VideoDone значение true
475 Вызывает Samples.Reset()
476 Вызывает SourceReader.Reset()
478 Записывает в MediaSourceChanged значение false
```

<a id="sym-461387"></a>

## FMfMediaTracks::TickAudio

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 482 · function

```
void FMfMediaTracks::TickAudio(float Rate,FTimespan Time)
```

AST · строки 482–494

```
484 Объявляет — FScopeLock Lock(&CriticalSection);
486 Если ((Rate <= 0.0f) || (Rate > 2.0f))
488   Завершает вызов без значения
491 Записывает в AudioSampleRange значение TRange<FTimespan>::AtMost(Time + FTimespan::FromSeconds(Rate))
493 Вызывает UpdateAudio()
```

<a id="sym-461388"></a>

## FMfMediaTracks::TickInput

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 497 · function

```
void FMfMediaTracks::TickInput(float Rate,FTimespan Time)
```

AST · строки 497–518

```
499 Объявляет — FScopeLock Lock(&CriticalSection);
501 Если (Rate > 0.0f)
503   Записывает в CaptionSampleRange значение TRange<FTimespan>::AtMost(Time)
505 Иначе
505   Если (Rate < 0.0f)
507     Записывает в CaptionSampleRange значение TRange<FTimespan>::AtLeast(Time)
509   Иначе
514 Записывает в VideoSampleRange значение CaptionSampleRange
516 Вызывает UpdateCaptions()
517 Вызывает UpdateVideo()
```

<a id="sym-461389"></a>

## FMfMediaTracks::GetAudioTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 524 · function

```
bool FMfMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 524–541

```
526 Объявляет — FScopeLock Lock(&CriticalSection);
528 Объявляет — const FFormat* Format = GetAudioFormat(TrackIndex, FormatIndex);
530 Если (Format == nullptr)
532   Возвращает false
535 Записывает в OutFormat.BitsPerSample значение Format->Audio.BitsPerSample
536 Записывает в OutFormat.NumChannels значение Format->Audio.NumChannels
537 Записывает в OutFormat.SampleRate значение Format->Audio.SampleRate
538 Записывает в OutFormat.TypeName значение Format->TypeName
540 Возвращает true
```

<a id="sym-461390"></a>

## FMfMediaTracks::GetNumTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 544 · function

```
int32 FMfMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 544–564

```
546 Объявляет — FScopeLock Lock(&CriticalSection);
548 Выбор ветви — switch (TrackType)
550   Ветка EMediaTrackType::Audio
551     Возвращает AudioTracks.Num()
553   Ветка EMediaTrackType::Caption
554     Возвращает CaptionTracks.Num()
556   Ветка EMediaTrackType::Video
557     Возвращает VideoTracks.Num()
559   Ветка default
560     Выходит из ближайшего цикла или switch — break;
563 Возвращает 0
```

<a id="sym-461391"></a>

## FMfMediaTracks::GetNumTrackFormats

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 567 · function

```
int32 FMfMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 567–596

```
569 Объявляет — FScopeLock Lock(&CriticalSection);
571 Выбор ветви — switch (TrackType)
573   Ветка EMediaTrackType::Audio
574     Если (AudioTracks.IsValidIndex(TrackIndex))
576       Возвращает AudioTracks[TrackIndex].Formats.Num()
579   Ветка EMediaTrackType::Caption
580     Если (CaptionTracks.IsValidIndex(TrackIndex))
582       Возвращает 1
585   Ветка EMediaTrackType::Video
586     Если (VideoTracks.IsValidIndex(TrackIndex))
588       Возвращает VideoTracks[TrackIndex].Formats.Num()
591   Ветка default
592     Выходит из ближайшего цикла или switch — break;
595 Возвращает 0
```

<a id="sym-461392"></a>

## FMfMediaTracks::GetSelectedTrack

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 599 · function

```
int32 FMfMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 599–617

```
601 Выбор ветви — switch (TrackType)
603   Ветка EMediaTrackType::Audio
604     Возвращает SelectedAudioTrack
606   Ветка EMediaTrackType::Caption
607     Возвращает SelectedCaptionTrack
609   Ветка EMediaTrackType::Video
610     Возвращает SelectedVideoTrack
612   Ветка default
613     Выходит из ближайшего цикла или switch — break;
616 Возвращает INDEX_NONE
```

<a id="sym-461393"></a>

## FMfMediaTracks::GetTrackDisplayName

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 620 · function

```
FText FMfMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 620–652

```
622 Объявляет — FScopeLock Lock(&CriticalSection);
624 Выбор ветви — switch (TrackType)
626   Ветка EMediaTrackType::Audio
627     Если (AudioTracks.IsValidIndex(TrackIndex))
629       Возвращает AudioTracks[TrackIndex].DisplayName
631     Выходит из ближайшего цикла или switch — break;
633   Ветка EMediaTrackType::Caption
634     Если (CaptionTracks.IsValidIndex(TrackIndex))
636       Возвращает CaptionTracks[TrackIndex].DisplayName
638     Выходит из ближайшего цикла или switch — break;
640   Ветка EMediaTrackType::Video
641     Если (VideoTracks.IsValidIndex(TrackIndex))
643       Возвращает VideoTracks[TrackIndex].DisplayName
645     Выходит из ближайшего цикла или switch — break;
647   Ветка default
648     Выходит из ближайшего цикла или switch — break;
651 Возвращает FText::GetEmpty()
```

<a id="sym-461394"></a>

## FMfMediaTracks::GetTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 655 · function

```
int32 FMfMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 655–661

```
657 Объявляет — FScopeLock Lock(&CriticalSection);
659 Объявляет — const FTrack* Track = GetTrack(TrackType, TrackIndex);
660 Возвращает (Track != nullptr) ? Track->SelectedFormat : INDEX_NONE
```

<a id="sym-461395"></a>

## FMfMediaTracks::GetTrackLanguage

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 664 · function

```
FString FMfMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 664–696

```
666 Объявляет — FScopeLock Lock(&CriticalSection);
668 Выбор ветви — switch (TrackType)
670   Ветка EMediaTrackType::Audio
671     Если (AudioTracks.IsValidIndex(TrackIndex))
673       Возвращает AudioTracks[TrackIndex].Language
675     Выходит из ближайшего цикла или switch — break;
677   Ветка EMediaTrackType::Caption
678     Если (CaptionTracks.IsValidIndex(TrackIndex))
680       Возвращает CaptionTracks[TrackIndex].Language
682     Выходит из ближайшего цикла или switch — break;
684   Ветка EMediaTrackType::Video
685     Если (VideoTracks.IsValidIndex(TrackIndex))
687       Возвращает VideoTracks[TrackIndex].Language
689     Выходит из ближайшего цикла или switch — break;
691   Ветка default
692     Выходит из ближайшего цикла или switch — break;
695 Возвращает FString()
```

<a id="sym-461396"></a>

## FMfMediaTracks::GetTrackName

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 699 · function

```
FString FMfMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 699–731

```
701 Объявляет — FScopeLock Lock(&CriticalSection);
703 Выбор ветви — switch (TrackType)
705   Ветка EMediaTrackType::Audio
706     Если (AudioTracks.IsValidIndex(TrackIndex))
708       Возвращает AudioTracks[TrackIndex].Name
710     Выходит из ближайшего цикла или switch — break;
712   Ветка EMediaTrackType::Caption
713     Если (CaptionTracks.IsValidIndex(TrackIndex))
715       Возвращает CaptionTracks[TrackIndex].Name
717     Выходит из ближайшего цикла или switch — break;
719   Ветка EMediaTrackType::Video
720     Если (VideoTracks.IsValidIndex(TrackIndex))
722       Возвращает VideoTracks[TrackIndex].Name
724     Выходит из ближайшего цикла или switch — break;
726   Ветка default
727     Выходит из ближайшего цикла или switch — break;
730 Возвращает FString()
```

<a id="sym-461397"></a>

## FMfMediaTracks::GetVideoTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 734 · function

```
bool FMfMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 734–751

```
736 Объявляет — FScopeLock Lock(&CriticalSection);
738 Объявляет — const FFormat* Format = GetVideoFormat(TrackIndex, FormatIndex);
740 Если (Format == nullptr)
742   Возвращает false
745 Записывает в OutFormat.Dim значение Format->Video.OutputDim
746 Записывает в OutFormat.FrameRate значение Format->Video.FrameRate
747 Записывает в OutFormat.FrameRates значение Format->Video.FrameRates
748 Записывает в OutFormat.TypeName значение Format->TypeName
750 Возвращает true
```

<a id="sym-461398"></a>

## FMfMediaTracks::SelectTrack

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 754 · function

```
bool FMfMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST · строки 754–848

```
756 Если (SourceReader == nullptr)
758   Возвращает false
761 Вызывает UE_LOGF(LogMfMedia, Verbose, "Session %p: Selecting %ls track %i", this, *MediaUtils::TrackTypeToString(TrackType), TrackIndex)
763 Объявляет — FScopeLock Lock(&CriticalSection);
765 Объявляет — int32* SelectedTrack = nullptr;
766 Объявляет — TArray<FTrack>* Tracks = nullptr;
768 Выбор ветви — switch (TrackType)
770   Ветка EMediaTrackType::Audio
771     Записывает в SelectedTrack значение &SelectedAudioTrack
772     Записывает в Tracks значение &AudioTracks
773     Выходит из ближайшего цикла или switch — break;
775   Ветка EMediaTrackType::Caption
776     Записывает в SelectedTrack значение &SelectedCaptionTrack
777     Записывает в Tracks значение &CaptionTracks
778     Выходит из ближайшего цикла или switch — break;
780   Ветка EMediaTrackType::Video
781     Записывает в SelectedTrack значение &SelectedVideoTrack
782     Записывает в Tracks значение &VideoTracks
783     Выходит из ближайшего цикла или switch — break;
785   Ветка default
786     Возвращает false
789 Вызывает check(SelectedTrack != nullptr)
790 Вызывает check(Tracks != nullptr)
792 Если (TrackIndex == *SelectedTrack)
794   Возвращает true
797 Если ((TrackIndex != INDEX_NONE) && !Tracks->IsValidIndex(TrackIndex))
799   Возвращает false
803 Если (*SelectedTrack != INDEX_NONE)
805   Объявляет — const DWORD StreamIndex = (*Tracks)[*SelectedTrack].StreamIndex;
807   Объявляет — const HRESULT Result = SourceReader->SetStreamSelection(StreamIndex, FALSE);
809   Если (FAILED(Result))
811     Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to deselect stream %i on source reader: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
812     Возвращает false
816   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Disabled stream %i", this, StreamIndex)
818   Записывает в *SelectedTrack значение INDEX_NONE
819   Записывает в SelectionChanged значение true
821   Объявляет — HRESULT Result = SourceReader->Flush(StreamIndex);
823   Если (FAILED(Result))
825     Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to flush deselected stream %i: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
830 Если (TrackIndex != INDEX_NONE)
832   Объявляет — const DWORD StreamIndex = (*Tracks)[TrackIndex].StreamIndex;
833   Объявляет — const HRESULT Result = SourceReader->SetStreamSelection(StreamIndex, TRUE);
835   Если (FAILED(Result))
837     Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to select stream %i on source reader: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
838     Возвращает false
841   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Enabled stream %i", this, StreamIndex)
843   Записывает в *SelectedTrack значение TrackIndex
844   Записывает в SelectionChanged значение true
847 Возвращает true
```

<a id="sym-461399"></a>

## FMfMediaTracks::SetTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 851 · function

```
bool FMfMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 851–917

```
853 Объявляет — FScopeLock Lock(&CriticalSection);
855 Объявляет — TArray<FTrack>* Tracks = nullptr;
858 Выбор ветви — switch (TrackType)
860   Ветка EMediaTrackType::Audio
861     Записывает в Tracks значение &AudioTracks
862     Выходит из ближайшего цикла или switch — break;
864   Ветка EMediaTrackType::Caption
865     Записывает в Tracks значение &CaptionTracks
866     Выходит из ближайшего цикла или switch — break;
868   Ветка EMediaTrackType::Video
869     Записывает в Tracks значение &VideoTracks
870     Выходит из ближайшего цикла или switch — break;
872   Ветка default
873     Возвращает false
874 Операция — ;
876 Вызывает check(Tracks != nullptr)
878 Если (!Tracks->IsValidIndex(TrackIndex))
880   Возвращает false
883 Объявляет — FTrack& Track = (*Tracks)[TrackIndex];
885 Если (Track.SelectedFormat == FormatIndex)
887   Возвращает true
890 Если (!Track.Formats.IsValidIndex(FormatIndex))
892   Возвращает false
896 Объявляет — const FFormat& Format = Track.Formats[FormatIndex];
898 Вызывает check(Format.InputType.IsValid())
899 Вызывает check(Format.OutputType.IsValid())
902 Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Setting format %i instead of %i on %ls track %i (%i formats)", this, FormatIndex, Track.SelectedFormat, *MediaUtils::TrackTypeToString(TrackType), TrackIndex, Track.Formats.Num())
904 Объявляет — HRESULT Result = SourceReader->SetCurrentMediaType(Track.StreamIndex, NULL, Format.OutputType);
906 Если (FAILED(Result))
908   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to set selected media type on reader for stream %i: %ls", this, Track.StreamIndex, *MfMedia::ResultToString(Result))
909   Возвращает false
913 Записывает в Track.SelectedFormat значение FormatIndex
914 Записывает в SelectionChanged значение true
916 Возвращает true
```

<a id="sym-461400"></a>

## FMfMediaTracks::AddStreamToTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 923 · function

```
bool FMfMediaTracks::AddStreamToTracks(uint32 StreamIndex,FString & OutInfo)
```

AST с фрагментами · строки 923–1375

```
925 Обновляет OutInfo операцией += с FString::Printf(TEXT("Stream %i\n"), StreamIndex)
928 Объявляет — TComPtr<IMFMediaType> CurrentMediaType;
930 Объявляет — const HRESULT Result = SourceReader->GetCurrentMediaType(StreamIndex, &CurrentMediaType);
932 Если (FAILED(Result))
934   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to get current media type in stream %i: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
935   Обновляет OutInfo операцией += с TEXT("\tfailed to get current format\n")
937   Возвращает false
942 Объявляет — GUID MajorType;
944 Объявляет — const HRESULT Result = CurrentMediaType->GetGUID(MF_MT_MAJOR_TYPE, &MajorType);
946 Если (FAILED(Result))
948   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to determine major type of stream %i: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
949   Обновляет OutInfo операцией += с TEXT("\tfailed to determine MajorType\n")
951   Возвращает false
954 Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Major type of stream %i is %ls", this, StreamIndex, *MfMedia::MajorTypeToString(MajorType))
955 Обновляет OutInfo операцией += с FString::Printf(TEXT("\tType: %s\n"), *MfMedia::MajorTypeToString(MajorType))
957 Если ((MajorType != MFMediaType_Audio) && (MajorType != MFMediaType_SAMI) && (MajorType != MFMediaType_Video))
961   Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Unsupported major type %ls of stream %i", this, *MfMedia::MajorTypeToString(MajorType), StreamIndex)
962   Обновляет OutInfo операцией += с TEXT("\tMajorType is not supported\n")
964   Возвращает false
969 Объявляет — BOOL Protected = FALSE;
971 Объявляет — PROPVARIANT ProtectedAttrib;
973 Если (SUCCEEDED(SourceReader->GetPresentationAttribute(StreamIndex, MF_SD_PROTECTED, &ProtectedAttrib)))
975   Записывает в Protected значение (ProtectedAttrib.vt == VT_BOOL) && (ProtectedAttrib.boolVal == VARIANT_TRUE)
976   Вызывает ::PropVariantClear(&ProtectedAttrib)
978   Если (Protected == TRUE)
980     Обновляет OutInfo операцией += с FString::Printf(TEXT("\tProtected content\n"))
986 Объявляет — FTrack* Track = nullptr;
988 Если (MajorType == MFMediaType_Audio)
990   Объявляет — const int32 TrackIndex = AudioTracks.AddDefaulted();
991   Записывает в Track значение &AudioTracks[TrackIndex]
993 Иначе
993   Если (MajorType == MFMediaType_SAMI)
995     Объявляет — const int32 TrackIndex = CaptionTracks.AddDefaulted();
996     Записывает в Track значение &CaptionTracks[TrackIndex]
998   Иначе
998     Если (MajorType == MFMediaType_Video)
1000       Объявляет — const int32 TrackIndex = VideoTracks.AddDefaulted();
1001       Записывает в Track значение &VideoTracks[TrackIndex]
1004 Вызывает check(Track != nullptr)
1005 Записывает в Track->SelectedFormat значение INDEX_NONE
1008 Объявляет — const bool AllowNonStandardCodecs = false;
1010 Объявляет — int32 TypeIndex = INDEX_NONE;
1012 Цикл с условием — while (true)
1014   Операция — ++TypeIndex
1017   Объявляет — TComPtr<IMFMediaType> MediaType;
1019   Объявляет — const HRESULT Result = SourceReader->GetNativeMediaType(StreamIndex, TypeIndex, &MediaType);
1021   Если (Result == MF_E_NO_MORE_TYPES)
1023     Выходит из ближайшего цикла или switch — break;
1026   Обновляет OutInfo операцией += с FString::Printf(TEXT("\tFormat %i\n"), TypeIndex)
1028   Если (FAILED(Result))
1030     Обновляет OutInfo операцией += с TEXT("\t\tfailed to get media type\n")
1032     Переходит к следующей итерации — continue;
1037   Объявляет — GUID SubType;
1039   Если (MajorType == MFMediaType_SAMI)
1041     Вызывает FMemory::Memzero(SubType)
1043   Иначе
1045     Объявляет — const HRESULT Result = MediaType->GetGUID(MF_MT_SUBTYPE, &SubType);
1047     Если (FAILED(Result))
1049       Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to get sub-type of format %i in stream %i: %ls", this, TypeIndex, StreamIndex, *MfMedia::ResultToString(Result))
1050       Обновляет OutInfo операцией += с TEXT("\t\tfailed to get sub-type\n")
1052       Переходит к следующей итерации — continue;
1052       Операция — ;
1056   Объявляет — const FString TypeName = MfMedia::SubTypeToString(SubType);
1057   Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tCodec: %s\n"), *TypeName)
1060   Объявляет — TComPtr<IMFMediaType> OutputType = MfMedia::CreateOutputType(MajorType, SubType, AllowNonStandardCodecs);
1062   Если (!OutputType.IsValid())
1064     Обновляет OutInfo операцией += с TEXT("\t\tfailed to create output type\n")
1066     Переходит к следующей итерации — continue;
1070   Объявляет — int32 FormatIndex = INDEX_NONE;
1072   Если (MajorType == MFMediaType_Audio)
1074     Объявляет — const uint32 BitsPerSample = ::MFGetAttributeUINT32(MediaType, MF_MT_AUDIO_BITS_PER_SAMPLE, 16);
1075     Объявляет — const uint32 NumChannels = ::MFGetAttributeUINT32(MediaType, MF_MT_AUDIO_NUM_CHANNELS, 0);
1076     Объявляет — const uint32 SampleRate = ::MFGetAttributeUINT32(MediaType, MF_MT_AUDIO_SAMPLES_PER_SECOND, 0);
1078     Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { BitsPerSample, NumChannels, SampleRate }, { 0 } })
1090     Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tChannels: %i\n"), NumChannels)
1091     Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tSample Rate: %i Hz\n"), SampleRate)
1092     Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tBits Per Sample: %i\n"), BitsPerSample)
1094   Иначе
1094     Если (MajorType == MFMediaType_SAMI)
1096       Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { 0 }, { 0 } })
1104     Иначе
1104       Если (MajorType == MFMediaType_Video)
1106         Объявляет — GUID OutputSubType;
1108         Объявляет — const HRESULT Result = OutputType->GetGUID(MF_MT_SUBTYPE, &OutputSubType);
1110         Если (FAILED(Result))
1112           Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to get video output sub-type for stream %i: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
1113           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tfailed to get sub-type"))
1115           Переходит к следующей итерации — continue;
1119         Объявляет — const uint32 BitRate = ::MFGetAttributeUINT32(MediaType, MF_MT_AVG_BITRATE, 0);
1121         Объявляет — FIntPoint OutputDim;
1123         Если (SUCCEEDED(::MFGetAttributeSize(MediaType, MF_MT_FRAME_SIZE, (UINT32*)&OutputDim.X, (UINT32*)&OutputDim.Y)))
1125           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tDimensions: %i x %i\n"), OutputDim.X, OutputDim.Y)
1127         Иначе
1129           Записывает в OutputDim значение FIntPoint::ZeroValue
1130           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tDimensions: n/a\n"))
1134         Объявляет — float FrameRate;
1136         Объявляет — UINT32 Numerator = 0;
1137         Объявляет — UINT32 Denominator = 1;
1139         Если (SUCCEEDED(::MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE, &Numerator, &Denominator)))
1141           Записывает в FrameRate значение static_cast<float>(Numerator) / Denominator
1142           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tFrame Rate: %g fps\n"), FrameRate)
1144         Иначе
1146           Записывает в FrameRate значение 0.0f
1147           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tFrame Rate: n/a\n"))
1151         Объявляет — TRange<float> FrameRates;
1153         Объявляет — UINT32 Numerator = 0;
1154         Объявляет — UINT32 Denominator = 1;
1155         Объявляет — float Min = -1.0f;
1156         Объявляет — float Max = -1.0f;
1158         Если (SUCCEEDED(::MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE_RANGE_MIN, &Numerator, &Denominator)))
1160           Записывает в Min значение static_cast<float>(Numerator) / Denominator
1163         Если (SUCCEEDED(::MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE_RANGE_MAX, &Numerator, &Denominator)))
1165           Записывает в Max значение static_cast<float>(Numerator) / Denominator
1168         Если ((Min >= 0.0f) && (Max >= 0.0f))
1170           Записывает в FrameRates значение TRange<float>::Inclusive(Min, Max)
1172         Иначе
1174           Записывает в FrameRates значение TRange<float>(FrameRate)
1177         Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tFrame Rate Range: %g - %g fps\n"), FrameRates.GetLowerBoundValue(), FrameRates.GetUpperBoundValue())
1179         Если (FrameRates.IsDegenerate() && (FrameRates.GetLowerBoundValue() == 1.0f))
1181           Обновляет OutInfo операцией += с FString::Printf(TEXT("\t\tpossibly a still image stream (may not work)\n"))
1185         Объявляет — FIntPoint BufferDim;
1186         Объявляет — uint32 BufferStride;
1187         Объявляет — EMediaTextureSampleFormat SampleFormat;
1189         Ветка препроцессора — #if PLATFORM_WINDOWS
1190           Если (OutputSubType == MFVideoFormat_NV12)
1193             Записывает в BufferDim значение FIntPoint(Align(OutputDim.X, 16), Align(OutputDim.Y, 16) * 3 / 2)
1194             Записывает в BufferStride значение BufferDim.X
1195             Записывает в SampleFormat значение EMediaTextureSampleFormat::CharNV12
1197           Ветка препроцессора — #if PLATFORM_WINDOWS
1198             Объявляет — else if (OutputSubType == MFVideoFormat_RGB32)
1200             Записывает в BufferDim значение OutputDim
1201             Записывает в BufferStride значение OutputDim.X * 4
1202             Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBMP
1204             Операция — else { int32 AlignedOutputX = OutputDim.X
1208             Если ((SubType == MFVideoFormat_H264) || (SubType == MFVideoFormat_H264_ES))
1210               Записывает в AlignedOutputX значение Align(AlignedOutputX, 16)
1213             Объявляет — int32 SampleStride = AlignedOutputX * 2;
1215             Если (SampleStride < 0)
1217               Записывает в SampleStride значение -SampleStride
1220             Записывает в BufferDim значение FIntPoint(AlignedOutputX / 2, OutputDim.Y)
1221             Записывает в BufferStride значение SampleStride
1222             Записывает в SampleFormat значение EMediaTextureSampleFormat::CharYUY2
1223             Фрагмент с неоднозначным синтаксисом — }
1225           Фрагмент с неоднозначным синтаксисом — }
1227           Ветка препроцессора — #if PLATFORM_WINDOWS
1228             Объявляет — GUID FormatType = GUID_NULL;
1233             Если (SUCCEEDED(MediaType->GetGUID(MF_MT_AM_FORMAT_TYPE, &FormatType)))
1235               Если (FormatType == FORMAT_VideoInfo)
1237                 Цикл — for (int32 Index = Track->Formats.Num() - 1; Index >= 0; --Index)
1239                   Объявляет — const FFormat& Format = Track->Formats[Index];
1241                   Если ((Format.Video.FormatType == FORMAT_VideoInfo2) && (Format.Video.FrameRates == FrameRates) && (Format.Video.OutputDim == OutputDim) && (Format.TypeName == TypeName))
1246                     Записывает в FormatIndex значение Index
1248                     Выходит из ближайшего цикла или switch — break;
1252               Иначе
1252                 Если (FormatType == FORMAT_VideoInfo2)
1254                   Цикл — for (int32 Index = Track->Formats.Num() - 1; Index >= 0; --Index)
1256                     Объявляет — FFormat& Format = Track->Formats[Index];
1258                     Если ((Format.Video.FormatType == FORMAT_VideoInfo) && (Format.Video.FrameRates == FrameRates) && (Format.Video.OutputDim == OutputDim) && (Format.TypeName == TypeName))
1263                       Записывает в Format.InputType значение MediaType
1264                       Записывает в FormatIndex значение Index
1266                       Выходит из ближайшего цикла или switch — break;
1272             Если (FormatIndex == INDEX_NONE)
1274               Записывает в FormatIndex значение Track->Formats.Add({ MediaType, OutputType, TypeName, { 0 }, { BitRate, BufferDim, BufferStride, FormatType, FrameRate, FrameRates, OutputDim, SampleFormat } })
1293         Операция — else { check(false)
1298   Если (MediaType == CurrentMediaType)
1300     Объявляет — const HRESULT Result = SourceReader->SetCurrentMediaType(StreamIndex, NULL, OutputType);
1302     Если (SUCCEEDED(Result))
1304       Записывает в Track->SelectedFormat значение FormatIndex
1306     Иначе
1308       Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Failed to set current media type on reader for stream %i: %ls", this, Track->StreamIndex, *MfMedia::ResultToString(Result))
1314 Если (Track->SelectedFormat == INDEX_NONE)
1316   Цикл — for (int32 FormatIndex = 0; FormatIndex < Track->Formats.Num(); ++FormatIndex)
1318     Объявляет — const FFormat& Format = Track->Formats[FormatIndex];
1319     Объявляет — const HRESULT Result = SourceReader->SetCurrentMediaType(StreamIndex, NULL, Format.OutputType);
1321     Если (SUCCEEDED(Result))
1323       Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: Picked default format %i for stream %i", this, FormatIndex, StreamIndex)
1324       Записывает в Track->SelectedFormat значение FormatIndex
1325       Выходит из ближайшего цикла или switch — break;
1329   Если (Track->SelectedFormat == INDEX_NONE)
1331     Вызывает UE_LOGF(LogMfMedia, Verbose, "Tracks %p: No supported media types found in stream %i", this, StreamIndex)
1332     Обновляет OutInfo операцией += с TEXT("\tunsupported media type\n")
1337 Объявляет — PROPVARIANT LanguageAttrib;
1339 Если (SUCCEEDED(SourceReader->GetPresentationAttribute(StreamIndex, MF_SD_LANGUAGE, &LanguageAttrib)))
1341   Если ((LanguageAttrib.vt == VT_LPWSTR) || (LanguageAttrib.vt == VT_BSTR))
1343     Если (LanguageAttrib.pwszVal != NULL)
1345       Записывает в Track->Language значение LanguageAttrib.pwszVal
1349   Вызывает ::PropVariantClear(&LanguageAttrib)
1352 Объявляет — PROPVARIANT NameAttrib;
1354 Если (SUCCEEDED(SourceReader->GetPresentationAttribute(StreamIndex, MF_SD_STREAM_NAME, &NameAttrib)))
1356   Если ((NameAttrib.vt == VT_LPWSTR) || (NameAttrib.vt == VT_BSTR))
1358     Если (NameAttrib.pwszVal != NULL)
1360       Записывает в Track->Name значение NameAttrib.pwszVal
1364   Вызывает ::PropVariantClear(&NameAttrib)
1367 Записывает в Track->DisplayName значение (Track->Name.IsEmpty()) ? FText::Format(LOCTEXT("UnnamedStreamFormat", "Unnamed Track (Stream {0})"), FText::AsNumber((uint32)StreamIndex)) : FText::FromString(Track->Name)
1371 Записывает в Track->Protected значение (Protected == TRUE)
1372 Записывает в Track->StreamIndex значение StreamIndex
1374 Возвращает true
```

<a id="sym-461401"></a>

## FMfMediaTracks::GetAudioFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1378 · function

```
const FMfMediaTracks::FFormat * FMfMediaTracks::GetAudioFormat(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 1378–1391

```
1380 Если (AudioTracks.IsValidIndex(TrackIndex))
1382   Объявляет — const FTrack& Track = AudioTracks[TrackIndex];
1384   Если (Track.Formats.IsValidIndex(FormatIndex))
1386     Возвращает &Track.Formats[FormatIndex]
1390 Возвращает nullptr
```

<a id="sym-461402"></a>

## FMfMediaTracks::GetTrack

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1394 · function

```
const FMfMediaTracks::FTrack * FMfMediaTracks::GetTrack(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 1394–1421

```
1396 Выбор ветви — switch (TrackType)
1398   Ветка EMediaTrackType::Audio
1399     Если (AudioTracks.IsValidIndex(TrackIndex))
1401       Возвращает &AudioTracks[TrackIndex]
1404   Ветка EMediaTrackType::Caption
1405     Если (CaptionTracks.IsValidIndex(TrackIndex))
1407       Возвращает &CaptionTracks[TrackIndex]
1410   Ветка EMediaTrackType::Video
1411     Если (VideoTracks.IsValidIndex(TrackIndex))
1413       Возвращает &VideoTracks[TrackIndex]
1416   Ветка default
1417     Выходит из ближайшего цикла или switch — break;
1420 Возвращает nullptr
```

<a id="sym-461403"></a>

## FMfMediaTracks::GetVideoFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1424 · function

```
const FMfMediaTracks::FFormat * FMfMediaTracks::GetVideoFormat(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 1424–1437

```
1426 Если (VideoTracks.IsValidIndex(TrackIndex))
1428   Объявляет — const FTrack& Track = VideoTracks[TrackIndex];
1430   Если (Track.Formats.IsValidIndex(FormatIndex))
1432     Возвращает &Track.Formats[FormatIndex]
1436 Возвращает nullptr
```

<a id="sym-461404"></a>

## FMfMediaTracks::RequestSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1440 · function

```
bool FMfMediaTracks::RequestSample(DWORD StreamIndex)
```

AST · строки 1440–1492

```
1442 Если (SelectedAudioTrack != INDEX_NONE && AudioTracks[SelectedAudioTrack].StreamIndex == StreamIndex)
1444   Если (Samples->NumAudioSamples() >= FMediaPlayerQueueDepths::MaxAudioSinkDepth)
1446     Возвращает false
1449 Иначе
1449   Если (SelectedCaptionTrack != INDEX_NONE && CaptionTracks[SelectedCaptionTrack].StreamIndex == StreamIndex)
1451     Если (Samples->NumCaptionSamples() >= FMediaPlayerQueueDepths::MaxCaptionSinkDepth)
1453       Возвращает false
1456   Иначе
1456     Если (SelectedVideoTrack != INDEX_NONE && VideoTracks[SelectedVideoTrack].StreamIndex == StreamIndex)
1458       Если (Samples->NumVideoSamples() >= FMediaPlayerQueueDepths::MaxVideoSinkDepth)
1460         Возвращает false
1464 Ветка препроцессора — #if MFMEDIATRACKS_USE_ASYNCREADER
1465   Объявляет — const HRESULT Result = SourceReader->ReadSample(StreamIndex, 0, nullptr, nullptr, nullptr, nullptr);
1467   Ветка препроцессора — #else
1468     Объявляет — TComPtr<IMFSample> Sample;
1469     Объявляет — DWORD StreamFlags;
1470     Объявляет — LONGLONG Timestamp;
1472     Объявляет — const HRESULT Result = SourceReader->ReadSample(StreamIndex, 0, nullptr, &StreamFlags, &Timestamp, &Sample);
1475 Если (FAILED(Result))
1477   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Failed to request sample for stream %i: %ls", this, StreamIndex, *MfMedia::ResultToString(Result))
1478   Возвращает false
1481 Ветка препроцессора — #if MFMEDIATRACKS_USE_ASYNCREADER
1482   Возвращает true
1484   Ветка препроцессора — #else
1485     Если (SUCCEEDED(Result))
1487       Вызывает ProcessSample(Sample, Result, StreamFlags, StreamIndex, FTimespan(Timestamp))
1490     Возвращает false
```

<a id="sym-461405"></a>

## FMfMediaTracks::UpdateAudio

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1495 · function

```
void FMfMediaTracks::UpdateAudio()
```

AST · строки 1495–1517

```
1497 Если (AudioSamplePending)
1499   Завершает вызов без значения
1502 Если (AudioDone || AudioSampleRange.IsEmpty() || (SelectedAudioTrack == INDEX_NONE))
1504   Завершает вызов без значения
1507 Если ((LastAudioSampleTime != FTimespan::MinValue()) && !AudioSampleRange.Contains(LastAudioSampleTime))
1509   Завершает вызов без значения
1512 Ветка препроцессора — #if MFMEDIATRACKS_TRACE_SAMPLES
1513   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Requesting audio sample", this)
1516 Записывает в AudioSamplePending значение RequestSample(AudioTracks[SelectedAudioTrack].StreamIndex)
```

<a id="sym-461406"></a>

## FMfMediaTracks::UpdateCaptions

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1520 · function

```
void FMfMediaTracks::UpdateCaptions()
```

AST · строки 1520–1542

```
1522 Если (CaptionSamplePending)
1524   Завершает вызов без значения
1527 Если (CaptionDone || CaptionSampleRange.IsEmpty() || (SelectedCaptionTrack == INDEX_NONE))
1529   Завершает вызов без значения
1532 Если ((LastCaptionSampleTime != FTimespan::MinValue()) && !CaptionSampleRange.Contains(LastCaptionSampleTime))
1534   Завершает вызов без значения
1537 Ветка препроцессора — #if MFMEDIATRACKS_TRACE_SAMPLES
1538   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Requesting caption sample", this)
1541 Записывает в CaptionSamplePending значение RequestSample(CaptionTracks[SelectedCaptionTrack].StreamIndex)
```

<a id="sym-461407"></a>

## FMfMediaTracks::UpdateVideo

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.cpp, строка 1545 · function

```
void FMfMediaTracks::UpdateVideo()
```

AST · строки 1545–1567

```
1547 Если (VideoSamplePending)
1549   Завершает вызов без значения
1552 Если (VideoDone || VideoSampleRange.IsEmpty() || (SelectedVideoTrack == INDEX_NONE))
1554   Завершает вызов без значения
1557 Если ((LastVideoSampleTime != FTimespan::MinValue()) && !VideoSampleRange.Contains(LastVideoSampleTime))
1559   Завершает вызов без значения
1562 Ветка препроцессора — #if MFMEDIATRACKS_TRACE_SAMPLES
1563   Вызывает UE_LOGF(LogMfMedia, VeryVerbose, "Tracks %p: Requesting video sample", this)
1566 Записывает в VideoSamplePending значение RequestSample(VideoTracks[SelectedVideoTrack].StreamIndex)
```

<a id="sym-461408"></a>

## FMfMediaTracks::FMfMediaTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 85 · prototype

```
FMfMediaTracks::FMfMediaTracks()
```

[Разбор связанной реализации](symbols-0462.md#sym-461375)

Комментарий исходника

```
Default constructor.
```

<a id="sym-461409"></a>

## FMfMediaTracks::~FMfMediaTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 88 · prototype

```
FMfMediaTracks::~FMfMediaTracks()
```

[Разбор связанной реализации](symbols-0462.md#sym-461376)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-461410"></a>

## FMfMediaTracks::AppendStats

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 97 · prototype

```
void FMfMediaTracks::AppendStats(FString & OutStats) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461377)

Комментарий исходника

```
Append track statistics information to the given string.

@param OutStats The string to append the statistics to.
```

<a id="sym-461411"></a>

## FMfMediaTracks::ClearFlags

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 104 · prototype

```
void FMfMediaTracks::ClearFlags()
```

[Разбор связанной реализации](symbols-0462.md#sym-461378)

Комментарий исходника

```
Clear the streams flags.

@see GetFlags
```

<a id="sym-461412"></a>

## FMfMediaTracks::GetDuration

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 112 · prototype

```
FTimespan FMfMediaTracks::GetDuration() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461379)

Комментарий исходника

```
Get the total duration of the current media source.

@return Media duration.
@see GetInfo, Initialize
```

<a id="sym-461413"></a>

## FMfMediaTracks::GetFlags

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 121 · prototype

```
void FMfMediaTracks::GetFlags(bool & OutMediaSourceChanged,bool & OutSelectionChanged) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461380)

Комментарий исходника

```
Get the current flags.

@param OutMediaSourceChanged Will indicate whether the media source changed.
@param OutSelectionChanged Will indicate whether the track selection changed.
@see ClearFlags
```

<a id="sym-461414"></a>

## FMfMediaTracks::GetInfo

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 129 · function

```
const FString & FMfMediaTracks::GetInfo() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Info
```

<a id="sym-461415"></a>

## FMfMediaTracks::GetMediaSource

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 140 · prototype

```
IMFMediaSource * FMfMediaTracks::GetMediaSource()
```

[Разбор связанной реализации](symbols-0462.md#sym-461381)

Комментарий исходника

```
Get the current media source object.

@return The media source, or nullptr if not initialized.
@see GetSourceReader
```

<a id="sym-461416"></a>

## FMfMediaTracks::GetSourceReader

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 148 · prototype

```
IMFSourceReader * FMfMediaTracks::GetSourceReader()
```

[Разбор связанной реализации](symbols-0462.md#sym-461382)

Комментарий исходника

```
Get the current source reader object.

@return The source reader, or nullptr if not initialized.
@see GetMediaSource
```

<a id="sym-461417"></a>

## FMfMediaTracks::Initialize

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 158 · prototype

```
void FMfMediaTracks::Initialize(IMFMediaSource * InMediaSource,IMFSourceReaderCallback * InSourceReaderCallback,const TSharedRef<FMediaSamples,ESPMode::ThreadSafe> & InSamples,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0462.md#sym-461383)

Комментарий исходника

```
Initialize the track collection.

@param InMediaSource The media source object.
@param InSourceReaderCallback The player's source reader callback.
@param InSamples The sample collection that receives output samples.
@see IsInitialized, Shutdown
```

<a id="sym-461418"></a>

## FMfMediaTracks::IsInitialized

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 166 · function

```
bool FMfMediaTracks::IsInitialized() const
```

AST · строки 166–169

```
168 Возвращает (MediaSource != NULL)
```

<a id="sym-461419"></a>

## FMfMediaTracks::ProcessSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 176 · prototype

```
void FMfMediaTracks::ProcessSample(IMFSample * Sample,HRESULT Status,DWORD StreamFlags,DWORD StreamIndex,FTimespan Time)
```

[Разбор связанной реализации](symbols-0462.md#sym-461384)

Комментарий исходника

```
Process a media sample from the source reader callback.

@param ReaderSample The sample to process.
```

<a id="sym-461420"></a>

## FMfMediaTracks::Restart

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 179 · prototype

```
void FMfMediaTracks::Restart()
```

[Разбор связанной реализации](symbols-0462.md#sym-461385)

Комментарий исходника

```
Restart stream sampling.
```

<a id="sym-461421"></a>

## FMfMediaTracks::Shutdown

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 186 · prototype

```
void FMfMediaTracks::Shutdown()
```

[Разбор связанной реализации](symbols-0462.md#sym-461386)

Комментарий исходника

```
Shut down the track collection.

@see Initialize, IsInitialized
```

<a id="sym-461422"></a>

## FMfMediaTracks::TickAudio

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 195 · prototype

```
void FMfMediaTracks::TickAudio(float Rate,FTimespan Time)
```

[Разбор связанной реализации](symbols-0462.md#sym-461387)

Комментарий исходника

```
Tick audio sample processing.

@param Rate The current playback rate.
@param Time The current presentation time.
@see TickVideo
```

<a id="sym-461423"></a>

## FMfMediaTracks::TickInput

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 204 · prototype

```
void FMfMediaTracks::TickInput(float Rate,FTimespan Time)
```

[Разбор связанной реализации](symbols-0462.md#sym-461388)

Комментарий исходника

```
Tick caption & video sample processing.

@param Rate The current playback rate.
@param Time The current presentation time.
@see TickAudio
```

<a id="sym-461424"></a>

## FMfMediaTracks::GetAudioTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 210 · prototype

```
bool FMfMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461389)

<a id="sym-461425"></a>

## FMfMediaTracks::GetNumTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 211 · prototype

```
int32 FMfMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461390)

<a id="sym-461426"></a>

## FMfMediaTracks::GetNumTrackFormats

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 212 · prototype

```
int32 FMfMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461391)

<a id="sym-461427"></a>

## FMfMediaTracks::GetSelectedTrack

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 213 · prototype

```
int32 FMfMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461392)

<a id="sym-461428"></a>

## FMfMediaTracks::GetTrackDisplayName

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 214 · prototype

```
FText FMfMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461393)

<a id="sym-461429"></a>

## FMfMediaTracks::GetTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 215 · prototype

```
int32 FMfMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461394)

<a id="sym-461430"></a>

## FMfMediaTracks::GetTrackLanguage

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 216 · prototype

```
FString FMfMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461395)

<a id="sym-461431"></a>

## FMfMediaTracks::GetTrackName

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 217 · prototype

```
FString FMfMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461396)

<a id="sym-461432"></a>

## FMfMediaTracks::GetVideoTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 218 · prototype

```
bool FMfMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461397)

<a id="sym-461433"></a>

## FMfMediaTracks::SelectTrack

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 219 · prototype

```
bool FMfMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0462.md#sym-461398)

<a id="sym-461434"></a>

## FMfMediaTracks::SetTrackFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 220 · prototype

```
bool FMfMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0462.md#sym-461399)

<a id="sym-461435"></a>

## FMfMediaTracks::AddStreamToTracks

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 231 · prototype

```
bool FMfMediaTracks::AddStreamToTracks(uint32 StreamIndex,FString & OutInfo)
```

[Разбор связанной реализации](symbols-0462.md#sym-461400)

Комментарий исходника

```
Adds the specified stream to the track collection.

@param StreamIndex The index number of the stream in the presentation descriptor.
@param OutInfo String to append debug information to.
@return true on success, false otherwise.
```

<a id="sym-461436"></a>

## FMfMediaTracks::GetAudioFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 241 · prototype

```
const FFormat * FMfMediaTracks::GetAudioFormat(int32 TrackIndex,int32 FormatIndex) const
```

Комментарий исходника

```
Get the specified audio format.

@param TrackIndex Index of the audio track that contains the format.
@param FormatIndex Index of the format to return.
@return Pointer to format, or nullptr if not found.
@see GetVideoFormat
```

<a id="sym-461437"></a>

## FMfMediaTracks::GetTrack

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 250 · prototype

```
const FTrack * FMfMediaTracks::GetTrack(EMediaTrackType TrackType,int32 TrackIndex) const
```

Комментарий исходника

```
Get the specified track information.

@param TrackType The type of track.
@param TrackIndex Index of the track to return.
@return Pointer to track, or nullptr if not found.
```

<a id="sym-461438"></a>

## FMfMediaTracks::GetVideoFormat

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 260 · prototype

```
const FFormat * FMfMediaTracks::GetVideoFormat(int32 TrackIndex,int32 FormatIndex) const
```

Комментарий исходника

```
Get the specified video format.

@param TrackIndex Index of the video track that contains the format.
@param FormatIndex Index of the format to return.
@return Pointer to format, or nullptr if not found.
@see GetAudioFormat
```

<a id="sym-461439"></a>

## FMfMediaTracks::RequestSample

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 268 · prototype

```
bool FMfMediaTracks::RequestSample(DWORD StreamIndex)
```

[Разбор связанной реализации](symbols-0462.md#sym-461404)

Комментарий исходника

```
Request a new media sample for the specified stream.

@param StreamIndex The index of the stream to request a sample for.
@return true if a sample was requested, false otherwise.
```

<a id="sym-461440"></a>

## FMfMediaTracks::UpdateAudio

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 275 · prototype

```
void FMfMediaTracks::UpdateAudio()
```

[Разбор связанной реализации](symbols-0462.md#sym-461405)

Комментарий исходника

```
Request more audio samples, if needed.

@see UpdateCaptions, UpdateVideo
```

<a id="sym-461441"></a>

## FMfMediaTracks::UpdateCaptions

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 282 · prototype

```
void FMfMediaTracks::UpdateCaptions()
```

[Разбор связанной реализации](symbols-0462.md#sym-461406)

Комментарий исходника

```
Request more caption samples, if needed.

@see UpdateAudio, UpdateVideo
```

<a id="sym-461442"></a>

## FMfMediaTracks::UpdateVideo

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 289 · prototype

```
void FMfMediaTracks::UpdateVideo()
```

[Разбор связанной реализации](symbols-0462.md#sym-461407)

Комментарий исходника

```
Request more video samples, if needed.

@see UpdateAudio, UpdateCaptions
```

<a id="sym-461443"></a>

## FMfMediaTracks::PlatformInitialize

Plugins/Media/MfMedia/Source/MfMedia/Private/Player/MfMediaTracks.h, строка 295 · prototype

```
void FMfMediaTracks::PlatformInitialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 244](symbols-0462.md#sym-461383)

<a id="sym-461444"></a>

## IMfMediaModule::CreatePlayer

Plugins/Media/MfMedia/Source/MfMedia/Public/IMfMediaModule.h, строка 26 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IMfMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-461445"></a>

## IMfMediaModule::~IMfMediaModule

Plugins/Media/MfMedia/Source/MfMedia/Public/IMfMediaModule.h, строка 31 · prototype

```
IMfMediaModule::~IMfMediaModule()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-461446"></a>

## UMfFileMediaSourceFactory::UMfFileMediaSourceFactory

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfFileMediaSourceFactory.cpp, строка 13 · function

```
UMfFileMediaSourceFactory::UMfFileMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–20

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает Formats.Add(TEXT("mp4;MPEG-4 Movie"))
18 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
19 Записывает в bEditorImport значение true
```

<a id="sym-461447"></a>

## UMfFileMediaSourceFactory::FactoryCanImport

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfFileMediaSourceFactory.cpp, строка 26 · function

```
bool UMfFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-461448"></a>

## UMfFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfFileMediaSourceFactory.cpp, строка 32 · function

```
UObject * UMfFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 32–38

```
34 Объявляет — UFileMediaSource* MediaSource = NewObject<UFileMediaSource>(InParent, InClass, InName, Flags);
35 Вызывает MediaSource->SetFilePath(CurrentFilename)
37 Возвращает MediaSource
```

<a id="sym-461449"></a>

## UMfFileMediaSourceFactory::FactoryCanImport

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfFileMediaSourceFactory.h, строка 23 · prototype

```
bool UMfFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0462.md#sym-461447)

<a id="sym-461450"></a>

## UMfFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfFileMediaSourceFactory.h, строка 24 · prototype

```
UObject * UMfFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0462.md#sym-461448)

<a id="sym-461451"></a>

## FMfMediaEditorModule::StartupModule

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfMediaEditorModule.cpp, строка 16 · function

```
void FMfMediaEditorModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-461452"></a>

## FMfMediaEditorModule::ShutdownModule

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfMediaEditorModule.cpp, строка 17 · function

```
void FMfMediaEditorModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-461453"></a>

## IMPLEMENT_MODULE

Plugins/Media/MfMedia/Source/MfMediaEditor/Private/MfMediaEditorModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FMfMediaEditorModule,MfMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-461454"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogMfMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-461455"></a>

## FMfMediaFactoryModule::FMfMediaFactoryModule

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 33 · function

```
FMfMediaFactoryModule::FMfMediaFactoryModule()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-461456"></a>

## FMfMediaFactoryModule::CanPlayUrl

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 40 · function

```
bool FMfMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 40–43

```
42 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-461457"></a>

## FMfMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 45 · function

```
int32 FMfMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 45–97

```
47 Объявляет — FString Scheme;
48 Объявляет — FString Location;
51 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
53   Если (OutErrors != nullptr)
55     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
58   Возвращает 0
61 Если (!SupportedUriSchemes.Contains(Scheme))
63   Если (OutErrors != nullptr)
65     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
68   Возвращает 0
72 Если (Scheme == TEXT("file"))
74   Объявляет — const FString Extension = FPaths::GetExtension(Location, false);
76   Если (!SupportedFileExtensions.Contains(Extension))
78     Если (OutErrors != nullptr)
80       Вызывает OutErrors->Add(FText::Format(LOCTEXT("ExtensionNotSupported", "The file extension '{0}' is not supported"), FText::FromString(Extension)))
83     Возвращает 0
88 Если ((OutWarnings != nullptr) && (Options != nullptr))
90   Если (Options->GetMediaOption("PrecacheFile", false) && (Scheme != TEXT("file")))
92     Вызывает OutWarnings->Add(LOCTEXT("PrecachingNotSupported", "Precaching is supported for local files only"))
96 Возвращает 80
```

<a id="sym-461458"></a>

## FMfMediaFactoryModule::CreatePlayer

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 99 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FMfMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 99–103

```
101 Объявляет — auto MfMediaModule = FModuleManager::LoadModulePtr<IMfMediaModule>("MfMedia");
102 Возвращает (MfMediaModule != nullptr) ? MfMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-461459"></a>

## FMfMediaFactoryModule::GetDisplayName

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 105 · function

```
FText FMfMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Microsoft Media Foundation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает LOCTEXT("MediaPlayerDisplayName", "Microsoft Media Foundation")
```

<a id="sym-461460"></a>

## FMfMediaFactoryModule::GetPlayerName

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 110 · function

```
FName FMfMediaFactoryModule::GetPlayerName() const
```

AST · строки 110–114

```
112 Объявляет — static FName PlayerName(TEXT("MfMedia"));
113 Возвращает PlayerName
```

<a id="sym-461461"></a>

## FMfMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 116 · function

```
FGuid FMfMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 116–120

```
118 Объявляет — static FGuid PlayerPluginGUID(0x6a5bd063, 0xe0854163, 0x867e5978, 0xf3eaa9f2);
119 Возвращает PlayerPluginGUID
```

<a id="sym-461462"></a>

## FMfMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 122 · function

```
const TArray<FString> & FMfMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 122–125

```
124 Возвращает SupportedPlatforms
```

<a id="sym-461463"></a>

## FMfMediaFactoryModule::SupportsFeature

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 127 · function

```
bool FMfMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 127–135

```
129 Возвращает ((Feature == EMediaFeature::AudioSamples) || (Feature == EMediaFeature::AudioTracks) || (Feature == EMediaFeature::CaptionTracks) || (Feature == EMediaFeature::OverlaySamples) || (Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-461464"></a>

## FMfMediaFactoryModule::StartupModule

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 141 · function

```
void FMfMediaFactoryModule::StartupModule()
```

AST · строки 141–201

```
144 Вызывает SupportedFileExtensions.Add(TEXT("mp4"))
145 Ветка препроцессора — #if MFMEDIAFACTORY_WINDOWS && MFMEDIAFACTORY_USE_WINDOWS
146   Вызывает SupportedFileExtensions.Add(TEXT("3g2"))
147   Вызывает SupportedFileExtensions.Add(TEXT("3gp"))
148   Вызывает SupportedFileExtensions.Add(TEXT("3gp2"))
149   Вызывает SupportedFileExtensions.Add(TEXT("3gpp"))
150   Вызывает SupportedFileExtensions.Add(TEXT("ac3"))
151   Вызывает SupportedFileExtensions.Add(TEXT("aif"))
152   Вызывает SupportedFileExtensions.Add(TEXT("aifc"))
153   Вызывает SupportedFileExtensions.Add(TEXT("aiff"))
154   Вызывает SupportedFileExtensions.Add(TEXT("amr"))
155   Вызывает SupportedFileExtensions.Add(TEXT("au"))
156   Вызывает SupportedFileExtensions.Add(TEXT("bwf"))
157   Вызывает SupportedFileExtensions.Add(TEXT("caf"))
158   Вызывает SupportedFileExtensions.Add(TEXT("cdda"))
159   Вызывает SupportedFileExtensions.Add(TEXT("m4a"))
160   Вызывает SupportedFileExtensions.Add(TEXT("m4v"))
161   Вызывает SupportedFileExtensions.Add(TEXT("mov"))
162   Вызывает SupportedFileExtensions.Add(TEXT("qt"))
163   Вызывает SupportedFileExtensions.Add(TEXT("sdv"))
164   Вызывает SupportedFileExtensions.Add(TEXT("snd"))
165   Вызывает SupportedFileExtensions.Add(TEXT("wav"))
166   Вызывает SupportedFileExtensions.Add(TEXT("wave"))
170 Вызывает AddSupportedPlatform(FGuid(0x21f5cd78, 0xc2824344, 0xa0f32e55, 0x28059b27))
171 Вызывает AddSupportedPlatform(FGuid(0x0df604e1, 0x12e44452, 0x80bee1c7, 0x4eb934b1))
172 Ветка препроцессора — #if MFMEDIAFACTORY_WINDOWS && MFMEDIAFACTORY_USE_WINDOWS
173   Вызывает AddSupportedPlatform(FGuid(0xd1d5f296, 0xff834a87, 0xb20faaa9, 0xd6b8e9a6))
175 Вызывает AddSupportedPlatform(FGuid(0x5636fbc1, 0xd2b54f62, 0xac8e7d4f, 0xb184b45a))
176 Вызывает AddSupportedPlatform(FGuid(0x941259d5, 0x0a2746aa, 0xadc0ba84, 0x4790ad8a))
177 Вызывает AddSupportedPlatform(FGuid(0xccf05903, 0x822b47e1, 0xb2236a28, 0xdfd78817))
178 Вызывает AddSupportedPlatform(FGuid(0xb596ce6f, 0xd8324a9c, 0x84e9f880, 0x21322535))
181 Вызывает SupportedUriSchemes.Add(TEXT("file"))
182 Ветка препроцессора — #if MFMEDIAFACTORY_ALLOW_HTTPS
183   Вызывает SupportedUriSchemes.Add(TEXT("https"))
185 Ветка препроцессора — #if MFMEDIAFACTORY_WINDOWS && MFMEDIAFACTORY_USE_WINDOWS
186   Вызывает SupportedUriSchemes.Add(TEXT("http"))
187   Вызывает SupportedUriSchemes.Add(TEXT("httpd"))
188   Вызывает SupportedUriSchemes.Add(TEXT("mms"))
189   Вызывает SupportedUriSchemes.Add(TEXT("rtsp"))
190   Вызывает SupportedUriSchemes.Add(TEXT("rtspt"))
191   Вызывает SupportedUriSchemes.Add(TEXT("rtspu"))
195 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
197 Если (MediaModule != nullptr)
199   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-461465"></a>

## FMfMediaFactoryModule::ShutdownModule

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 203 · function

```
void FMfMediaFactoryModule::ShutdownModule()
```

AST · строки 203–212

```
206 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
208 Если (MediaModule != nullptr)
210   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-461466"></a>

## FMfMediaFactoryModule::AddSupportedPlatform

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 215 · function

```
void FMfMediaFactoryModule::AddSupportedPlatform(const FGuid & PlatformGuid)
```

AST · строки 215–226

```
217 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
218 Если (MediaModule)
220   Объявляет — FName PlatformName = MediaModule->GetPlatformName(PlatformGuid);
221   Если (!PlatformName.IsNone())
223     Вызывает SupportedPlatforms.Add(PlatformName.ToString())
```

<a id="sym-461467"></a>

## IMPLEMENT_MODULE

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryModule.cpp, строка 241 · prototype

```
IMPLEMENT_MODULE(FMfMediaFactoryModule,MfMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-461468"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MfMedia/Source/MfMediaFactory/Private/MfMediaFactoryPrivate.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMfMediaFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the MfMediaFactory module.
```

<a id="sym-461469"></a>

## ApplyColorProcessingRGB

Plugins/Media/NDIMedia/Shaders/Private/NDIMediaShaders.usf, строка 33 · function

```
float3 ApplyColorProcessingRGB(float3 Color,float4x4 CSMtx,uint EOTF,uint ToneMapMethod=0)
```

AST · строки 33–59

```
36 Выбор ветви — switch(EOTF)
38   Ветка UE_Color_EEncoding_sRGB
38     Записывает в Color значение sRGBToLinear(Color)
38     Выходит из ближайшего цикла или switch — break;
39   Ветка UE_Color_EEncoding_ST2084
39     Записывает в Color значение ST2084ToLinear(Color)
39     Выходит из ближайшего цикла или switch — break;
40   Ветка UE_Color_EEncoding_SLog3
40     Записывает в Color значение SLog3ToLinear(Color)
40     Выходит из ближайшего цикла или switch — break;
41   Ветка UE_Color_EEncoding_HLG
41     Записывает в Color значение HLGToLinear(Color)
41     Выходит из ближайшего цикла или switch — break;
42   Ветка default
42     Выходит из ближайшего цикла или switch — break;
46 Объявляет — float4 Col4 = float4(Color, 1);
47 Записывает в Color.x значение dot(CSMtx[0], Col4)
48 Записывает в Color.y значение dot(CSMtx[1], Col4)
49 Записывает в Color.z значение dot(CSMtx[2], Col4)
51 Выбор ветви — switch(ToneMapMethod)
53   Ветка ToneMapMethod_Hable
53     Записывает в Color значение HableToneMap(Color)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ToneMapMethod_SimpleReinhard
54     Записывает в Color значение SimpleReinhardToneMap(Color)
54     Выходит из ближайшего цикла или switch — break;
55   Ветка default
55     Выходит из ближайшего цикла или switch — break;
58 Возвращает Color
```

<a id="sym-461470"></a>

## ApplyColorProcessing

Plugins/Media/NDIMedia/Shaders/Private/NDIMediaShaders.usf, строка 61 · function

```
float3 ApplyColorProcessing(float3 YUV,float4x4 YUVMtx,float4x4 CSMtx,uint EOTF,uint ToneMapMethod=0)
```

AST · строки 61–73

```
63 Объявляет — float3 Color;
64 Объявляет — float4 YUV4 = float4(YUV, 1);
65 Записывает в Color.x значение dot(YUVMtx[0], YUV4)
66 Записывает в Color.y значение dot(YUVMtx[1], YUV4)
67 Записывает в Color.z значение dot(YUVMtx[2], YUV4)
70 Записывает в Color значение max(Color, 0.0f)
72 Возвращает ApplyColorProcessingRGB(Color, CSMtx, EOTF, ToneMapMethod)
```

<a id="sym-461471"></a>

## UE::NDIDeviceProvider::Private::GetFindInstance

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 14 · function

```
TSharedPtr<FNDISourceFinder> UE::NDIDeviceProvider::Private::GetFindInstance()
```

AST · строки 14–21

```
16 Если (FNDIMediaModule* NdiModule = FNDIMediaModule::Get())
18   Возвращает NdiModule->GetFindInstance()
20 Возвращает nullptr
```

<a id="sym-461472"></a>

## FNDIDeviceProvider::GetProviderName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 24 · function

```
FName FNDIDeviceProvider::GetProviderName()
```

AST · строки 24–28

```
26 Объявляет — static FName NAME_Provider = "NDI";
27 Возвращает NAME_Provider
```

<a id="sym-461473"></a>

## FNDIDeviceProvider::GetProtocolName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 30 · function

```
FName FNDIDeviceProvider::GetProtocolName()
```

AST · строки 30–34

```
32 Объявляет — static FName NAME_Protocol = "ndi";
33 Возвращает NAME_Protocol
```

<a id="sym-461474"></a>

## FNDIDeviceProvider::GetFName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 36 · function

```
FName FNDIDeviceProvider::GetFName()
```

Возвращает результат GetProviderName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetProviderName()
```

<a id="sym-461475"></a>

## FNDIDeviceProvider::GetConnections

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 41 · function

```
TArray<FMediaIOConnection> FNDIDeviceProvider::GetConnections() const
```

AST · строки 41–44

```
43 Возвращает TArray<FMediaIOConnection>()
```

<a id="sym-461476"></a>

## FNDIDeviceProvider::GetConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 46 · function

```
TArray<FMediaIOConfiguration> FNDIDeviceProvider::GetConfigurations() const
```

Возвращает результат GetConfigurations с аргументами true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetConfigurations(true, true)
```

<a id="sym-461477"></a>

## FNDIDeviceProvider::GetConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 51 · function

```
TArray<FMediaIOConfiguration> FNDIDeviceProvider::GetConfigurations(bool bInAllowInput,bool) const
```

AST · строки 51–78

```
53 Объявляет — TArray<FMediaIOConfiguration> Results;
54 Если (bInAllowInput)
56   Если (const TSharedPtr<FNDISourceFinder> FindInstance = UE::NDIDeviceProvider::Private::GetFindInstance())
58     Объявляет — TArray<FNDISourceFinder::FNDISourceInfo> Sources = FindInstance->GetSources();
60     Объявляет — int32 DeviceId = 0;
61     Перебор — for (const FNDISourceFinder::FNDISourceInfo& Source : Sources)
63       Объявляет — FMediaIOConfiguration MediaConfiguration = GetDefaultConfiguration();
64       Записывает в MediaConfiguration.bIsInput значение true
66       Записывает в MediaConfiguration.MediaConnection.Device.DeviceName значение *Source.Name
67       Записывает в MediaConfiguration.MediaConnection.Device.DeviceIdentifier значение DeviceId
68       Записывает в MediaConfiguration.MediaConnection.Protocol значение GetProtocolName()
69       Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение 0
71       Операция — ++DeviceId
73       Вызывает Results.Add(MediaConfiguration)
77 Возвращает Results
```

<a id="sym-461478"></a>

## FNDIDeviceProvider::GetInputConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 80 · function

```
TArray<FMediaIOInputConfiguration> FNDIDeviceProvider::GetInputConfigurations() const
```

AST · строки 80–97

```
82 Объявляет — TArray<FMediaIOInputConfiguration> Results;
84 Объявляет — TArray<FMediaIOConfiguration> Configs = GetConfigurations(/*bInAllowInput*/true, /*bInAllowOutput*/false);
86 Объявляет — FMediaIOInputConfiguration DefaultInputConfiguration = GetDefaultInputConfiguration();
87 Записывает в DefaultInputConfiguration.KeyPortIdentifier значение 0
88 Записывает в DefaultInputConfiguration.InputType значение EMediaIOInputType::FillAndKey
90 Перебор — for (const FMediaIOConfiguration& Config : Configs)
92   Записывает в DefaultInputConfiguration.MediaConfiguration значение Config
93   Вызывает Results.Add(DefaultInputConfiguration)
95 Возвращает Results
```

<a id="sym-461479"></a>

## FNDIDeviceProvider::GetOutputConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 99 · function

```
TArray<FMediaIOOutputConfiguration> FNDIDeviceProvider::GetOutputConfigurations() const
```

AST · строки 99–102

```
101 Возвращает TArray<FMediaIOOutputConfiguration>()
```

<a id="sym-461480"></a>

## FNDIDeviceProvider::GetTimecodeConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 104 · function

```
TArray<FMediaIOVideoTimecodeConfiguration> FNDIDeviceProvider::GetTimecodeConfigurations() const
```

AST · строки 104–120

```
106 Объявляет — TArray<FMediaIOVideoTimecodeConfiguration> MediaConfigurations;
108 Объявляет — TArray<FMediaIOConfiguration> InputConfigurations = GetConfigurations(true, false);
110 Объявляет — FMediaIOVideoTimecodeConfiguration DefaultTimecodeConfiguration;
111 Вызывает MediaConfigurations.Reset(InputConfigurations.Num())
112 Перебор — for (const FMediaIOConfiguration& InputConfiguration : InputConfigurations)
114   Записывает в DefaultTimecodeConfiguration.MediaConfiguration значение InputConfiguration
115   Записывает в DefaultTimecodeConfiguration.TimecodeFormat значение EMediaIOAutoDetectableTimecodeFormat::LTC
116   Вызывает MediaConfigurations.Add(DefaultTimecodeConfiguration)
119 Возвращает MediaConfigurations
```

<a id="sym-461481"></a>

## FNDIDeviceProvider::GetDevices

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 122 · function

```
TArray<FMediaIODevice> FNDIDeviceProvider::GetDevices() const
```

AST · строки 122–142

```
124 Объявляет — TArray<FMediaIODevice> Results;
126 Если (const TSharedPtr<FNDISourceFinder> FindInstance = UE::NDIDeviceProvider::Private::GetFindInstance())
128   Объявляет — TArray<FNDISourceFinder::FNDISourceInfo> Sources = FindInstance->GetSources();
130   Объявляет — int32 DeviceId = 0;
131   Перебор — for (const FNDISourceFinder::FNDISourceInfo& Source : Sources)
133     Объявляет — FMediaIODevice Device;
134     Записывает в Device.DeviceName значение *Source.Name
135     Записывает в Device.DeviceIdentifier значение DeviceId
136     Вызывает Results.Add(Device)
137     Операция — ++DeviceId
141 Возвращает Results
```

<a id="sym-461482"></a>

## FNDIDeviceProvider::GetModes

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 145 · function

```
TArray<FMediaIOMode> FNDIDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

AST · строки 145–149

```
147 Объявляет — TArray<FMediaIOMode> Results;
148 Возвращает Results
```

<a id="sym-461483"></a>

## FNDIDeviceProvider::GetDefaultConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 151 · function

```
FMediaIOConfiguration FNDIDeviceProvider::GetDefaultConfiguration() const
```

AST · строки 151–160

```
153 Объявляет — FMediaIOConfiguration Configuration;
154 Записывает в Configuration.bIsInput значение true
155 Записывает в Configuration.MediaConnection.Device.DeviceIdentifier значение 1
156 Записывает в Configuration.MediaConnection.Protocol значение GetProtocolName()
157 Записывает в Configuration.MediaConnection.PortIdentifier значение 0
158 Записывает в Configuration.MediaMode значение GetDefaultMode()
159 Возвращает Configuration
```

<a id="sym-461484"></a>

## FNDIDeviceProvider::GetDefaultMode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 163 · function

```
FMediaIOMode FNDIDeviceProvider::GetDefaultMode() const
```

AST · строки 163–171

```
165 Объявляет — FMediaIOMode Mode;
166 Записывает в Mode.DeviceModeIdentifier значение 0
167 Записывает в Mode.FrameRate значение FFrameRate(30, 1)
168 Записывает в Mode.Resolution значение FIntPoint(1920, 1080)
169 Записывает в Mode.Standard значение EMediaIOStandardType::Progressive
170 Возвращает Mode
```

<a id="sym-461485"></a>

## FNDIDeviceProvider::GetDefaultInputConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 174 · function

```
FMediaIOInputConfiguration FNDIDeviceProvider::GetDefaultInputConfiguration() const
```

AST · строки 174–181

```
176 Объявляет — FMediaIOInputConfiguration Configuration;
177 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
178 Записывает в Configuration.MediaConfiguration.bIsInput значение true
179 Записывает в Configuration.InputType значение EMediaIOInputType::FillAndKey
180 Возвращает Configuration
```

<a id="sym-461486"></a>

## FNDIDeviceProvider::GetDefaultOutputConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 183 · function

```
FMediaIOOutputConfiguration FNDIDeviceProvider::GetDefaultOutputConfiguration() const
```

AST · строки 183–191

```
185 Объявляет — FMediaIOOutputConfiguration Configuration;
186 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
187 Записывает в Configuration.MediaConfiguration.bIsInput значение false
188 Записывает в Configuration.OutputReference значение EMediaIOReferenceType::FreeRun
189 Записывает в Configuration.OutputType значение EMediaIOOutputType::FillAndKey
190 Возвращает Configuration
```

<a id="sym-461487"></a>

## FNDIDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 193 · function

```
FMediaIOVideoTimecodeConfiguration FNDIDeviceProvider::GetDefaultTimecodeConfiguration() const
```

AST · строки 193–198

```
195 Объявляет — FMediaIOVideoTimecodeConfiguration Configuration;
196 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
197 Возвращает Configuration
```

<a id="sym-461488"></a>

## FNDIDeviceProvider::ToText

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 200 · function

```
FText FNDIDeviceProvider::ToText(const FMediaIOConfiguration & InConfiguration,bool bInIsAutoDetected) const
```

AST · строки 200–220

```
202 Если (bInIsAutoDetected)
204   Возвращает FText::Format(LOCTEXT("FMediaIOAutoConfigurationToText", "{0} - {1} [device{2}/auto]") , InConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(InConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConnection.Device.DeviceIdentifier) )
210 Если (InConfiguration.IsValid())
212   Возвращает FText::Format(LOCTEXT("FMediaIOConfigurationToText", "[{0}] - {1} [device{2}/{3}]") , InConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(InConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConnection.Device.DeviceIdentifier) , InConfiguration.MediaMode.GetModeName() )
219 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-461489"></a>

## FNDIDeviceProvider::ToText

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 223 · function

```
FText FNDIDeviceProvider::ToText(const FMediaIOConnection & InConnection) const
```

AST · строки 223–234

```
225 Если (InConnection.IsValid())
227   Возвращает FText::Format(LOCTEXT("FMediaIOConnectionToText", "{0} [device{1}]") , FText::FromName(InConnection.Device.DeviceName) , LOCTEXT("Device", "device") , FText::AsNumber(InConnection.Device.DeviceIdentifier) )
233 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-461490"></a>

## FNDIDeviceProvider::ToText

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.cpp, строка 236 · function

```
FText FNDIDeviceProvider::ToText(const FMediaIOOutputConfiguration & InConfiguration) const
```

AST · строки 236–249

```
238 Если (InConfiguration.IsValid())
240   Возвращает FText::Format(LOCTEXT("FMediaIOOutputConfigurationToText", "{0} - {1} [device{2}/{3}/{4}]") , InConfiguration.OutputType == EMediaIOOutputType::Fill ? LOCTEXT("Fill", "Fill") : LOCTEXT("FillAndKey", "Fill&Key") , FText::FromName(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier) , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , InConfiguration.MediaConfiguration.MediaMode.GetModeName() )
248 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-461491"></a>

## FNDIDeviceProvider::GetProviderName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 23 · prototype

```
FName FNDIDeviceProvider::GetProviderName()
```

[Разбор связанной реализации](symbols-0462.md#sym-461472)

<a id="sym-461492"></a>

## FNDIDeviceProvider::GetProtocolName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 24 · prototype

```
FName FNDIDeviceProvider::GetProtocolName()
```

[Разбор связанной реализации](symbols-0462.md#sym-461473)

<a id="sym-461493"></a>

## FNDIDeviceProvider::GetFName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 27 · prototype

```
FName FNDIDeviceProvider::GetFName()
```

[Разбор связанной реализации](symbols-0462.md#sym-461474)

Комментарий исходника

```
~ Begin IMediaIOCoreDeviceProvider
```

<a id="sym-461494"></a>

## FNDIDeviceProvider::GetConnections

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 29 · prototype

```
TArray<FMediaIOConnection> FNDIDeviceProvider::GetConnections() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461475)

<a id="sym-461495"></a>

## FNDIDeviceProvider::GetConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 30 · prototype

```
TArray<FMediaIOConfiguration> FNDIDeviceProvider::GetConfigurations() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461476)

<a id="sym-461496"></a>

## FNDIDeviceProvider::GetConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 31 · prototype

```
TArray<FMediaIOConfiguration> FNDIDeviceProvider::GetConfigurations(bool bInAllowInput,bool bInAllowOutput) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461477)

<a id="sym-461497"></a>

## FNDIDeviceProvider::GetDevices

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 32 · prototype

```
TArray<FMediaIODevice> FNDIDeviceProvider::GetDevices() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461481)

<a id="sym-461498"></a>

## FNDIDeviceProvider::GetModes

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 33 · prototype

```
TArray<FMediaIOMode> FNDIDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461482)

<a id="sym-461499"></a>

## FNDIDeviceProvider::GetInputConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 34 · prototype

```
TArray<FMediaIOInputConfiguration> FNDIDeviceProvider::GetInputConfigurations() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461478)

<a id="sym-461500"></a>

## FNDIDeviceProvider::GetOutputConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 35 · prototype

```
TArray<FMediaIOOutputConfiguration> FNDIDeviceProvider::GetOutputConfigurations() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461479)

<a id="sym-461501"></a>

## FNDIDeviceProvider::GetTimecodeConfigurations

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 36 · prototype

```
TArray<FMediaIOVideoTimecodeConfiguration> FNDIDeviceProvider::GetTimecodeConfigurations() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461480)

<a id="sym-461502"></a>

## FNDIDeviceProvider::GetDefaultConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 38 · prototype

```
FMediaIOConfiguration FNDIDeviceProvider::GetDefaultConfiguration() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461483)

<a id="sym-461503"></a>

## FNDIDeviceProvider::GetDefaultMode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 39 · prototype

```
FMediaIOMode FNDIDeviceProvider::GetDefaultMode() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461484)

<a id="sym-461504"></a>

## FNDIDeviceProvider::GetDefaultInputConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 40 · prototype

```
FMediaIOInputConfiguration FNDIDeviceProvider::GetDefaultInputConfiguration() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461485)

<a id="sym-461505"></a>

## FNDIDeviceProvider::GetDefaultOutputConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 41 · prototype

```
FMediaIOOutputConfiguration FNDIDeviceProvider::GetDefaultOutputConfiguration() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461486)

<a id="sym-461506"></a>

## FNDIDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 42 · prototype

```
FMediaIOVideoTimecodeConfiguration FNDIDeviceProvider::GetDefaultTimecodeConfiguration() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461487)

<a id="sym-461507"></a>

## FNDIDeviceProvider::ToText

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 44 · prototype

```
FText FNDIDeviceProvider::ToText(const FMediaIOConfiguration & InConfiguration,bool bInIsAutoDetected=false) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461488)

<a id="sym-461508"></a>

## FNDIDeviceProvider::ToText

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 45 · prototype

```
FText FNDIDeviceProvider::ToText(const FMediaIOConnection & InConnection) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461489)

<a id="sym-461509"></a>

## FNDIDeviceProvider::ToText

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 46 · prototype

```
FText FNDIDeviceProvider::ToText(const FMediaIOOutputConfiguration & InConfiguration) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461490)

<a id="sym-461510"></a>

## FNDIDeviceProvider::ShowInputTransportInSelector

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 49 · function

```
bool FNDIDeviceProvider::ShowInputTransportInSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-461511"></a>

## FNDIDeviceProvider::ShowInputKeyInSelector

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 50 · function

```
bool FNDIDeviceProvider::ShowInputKeyInSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-461512"></a>

## FNDIDeviceProvider::ShowOutputKeyInSelector

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIDeviceProvider.h, строка 51 · function

```
bool FNDIDeviceProvider::ShowOutputKeyInSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-461513"></a>

## UNDIMediaCapture::FNDICaptureInstance::FNDICaptureInstance

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 18 · function

```
UNDIMediaCapture::FNDICaptureInstance::FNDICaptureInstance(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNDILib,const UNDIMediaOutput & InMediaOutput)
```

AST · строки 18–89

```
19 Инициализирует — : NDILibHandle(InNDILib) , NDILib(InNDILib ? InNDILib->Lib : nullptr)
22 Записывает в FullSenderName значение InMediaOutput.GroupName.IsEmpty() ? InMediaOutput.SourceName : FString::Printf(TEXT("%s_%s"), *InMediaOutput.GroupName, *InMediaOutput.SourceName)
25 Если (NDILib != nullptr)
27   Объявляет — NDIlib_send_create_t SendDesc{};
29   Объявляет — FTCHARToUTF8 InNDIName(*InMediaOutput.SourceName);
30   Объявляет — FTCHARToUTF8 InGroup(*InMediaOutput.GroupName);
32   Записывает в SendDesc.p_ndi_name значение InNDIName.Get()
33   Записывает в SendDesc.p_groups значение (!InMediaOutput.GroupName.IsEmpty()) ? InGroup.Get() : nullptr
36   Записывает в SendDesc.clock_audio значение false
39   Записывает в SendDesc.clock_video значение true
41   Записывает в Sender значение NDILib->send_create(&SendDesc)
43   Если (Sender)
45     Вызывает NDILibHandle->Senders.Add(FullSenderName)
47   Иначе
50     Если (NDILibHandle->Senders.Contains(FullSenderName))
52       Вызывает UE_LOGF(LogNDIMedia, Error, "Failed to create NDI capture \"%ls\". A source of the same name has already been created.", *FullSenderName)
54     Иначе
56       Вызывает UE_LOGF(LogNDIMedia, Error, "Failed to create NDI capture \"%ls\".", *FullSenderName)
62 Записывает в FrameRate значение InMediaOutput.FrameRate
63 Записывает в OutputType значение InMediaOutput.OutputType
71 Записывает в bAsyncSend значение !InMediaOutput.bWaitForSyncEvent
73 Если (bAsyncSend)
81   Объявляет — static constexpr int32 NumVideoFrameBuffers = 3;
83   Вызывает VideoFrameBuffers.SetNum(NumVideoFrameBuffers)
87 Объявляет — static constexpr int32 NumAudioFrameBuffers = 2;
88 Вызывает AudioFrameBuffers.SetNum(NumAudioFrameBuffers)
```

<a id="sym-461514"></a>

## UNDIMediaCapture::FNDICaptureInstance::~FNDICaptureInstance

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 91 · function

```
UNDIMediaCapture::FNDICaptureInstance::~FNDICaptureInstance()
```

AST · строки 91–111

```
93 Если (Sender)
95   Если (NDILibHandle)
97     Вызывает NDILibHandle->Senders.Remove(FullSenderName)
100   Если (NDILib)
103     Вызывает NDILib->send_send_video_v2(Sender, nullptr)
106     Вызывает NDILib->send_destroy(Sender)
109   Записывает в Sender значение nullptr
```

<a id="sym-461515"></a>

## UNDIMediaCapture::FNDICaptureInstance::FVideoFrameBuffer::FVideoFrameBuffer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 119 · function

```
UNDIMediaCapture::FNDICaptureInstance::FVideoFrameBuffer::FVideoFrameBuffer(int32 InHeight,int32 InBytesPerRow)
```

AST · строки 119–124

```
120 Инициализирует — : Height(InHeight) , BytesPerRow(InBytesPerRow)
123 Вызывает Data.SetNumUninitialized(InHeight * InBytesPerRow, EAllowShrinking::Yes)
```

<a id="sym-461516"></a>

## UNDIMediaCapture::FNDICaptureInstance::FVideoFrameBuffer::EnsureSize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 126 · function

```
FVideoFrameBuffer * UNDIMediaCapture::FNDICaptureInstance::FVideoFrameBuffer::EnsureSize(int32 InHeight,int32 InBytesPerRow)
```

AST · строки 126–135

```
128 Если (Height != InHeight || BytesPerRow != InBytesPerRow)
130   Записывает в Height значение InHeight
131   Записывает в BytesPerRow значение InBytesPerRow
132   Вызывает Data.SetNumUninitialized(InHeight * InBytesPerRow, EAllowShrinking::Yes)
134 Возвращает this
```

<a id="sym-461517"></a>

## UNDIMediaCapture::FNDICaptureInstance::FVideoFrameBuffer::GetData

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 137 · function

```
uint8 * UNDIMediaCapture::FNDICaptureInstance::FVideoFrameBuffer::GetData()
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает Data.GetData()
```

<a id="sym-461518"></a>

## UNDIMediaCapture::FNDICaptureInstance::GetNextVideoFrameBuffer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 144 · function

```
FVideoFrameBuffer * UNDIMediaCapture::FNDICaptureInstance::GetNextVideoFrameBuffer(int InHeight,int InBytesPerRow)
```

AST · строки 144–161

```
147 Операция — VideoFrameBufferCurrentIndex++
148 Если (VideoFrameBufferCurrentIndex >= VideoFrameBuffers.Num())
150   Записывает в VideoFrameBufferCurrentIndex значение 0
154 Если (!VideoFrameBuffers[VideoFrameBufferCurrentIndex].IsValid())
156   Записывает в VideoFrameBuffers[VideoFrameBufferCurrentIndex] значение MakeUnique<FVideoFrameBuffer>(InHeight, InBytesPerRow)
160 Возвращает VideoFrameBuffers[VideoFrameBufferCurrentIndex]->EnsureSize(InHeight, InBytesPerRow)
```

<a id="sym-461519"></a>

## UNDIMediaCapture::FNDICaptureInstance::UpdateAudioOutput

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 163 · function

```
bool UNDIMediaCapture::FNDICaptureInstance::UpdateAudioOutput(const FAudioDeviceHandle & InAudioDeviceHandle,const UNDIMediaOutput & InMediaOutput)
```

AST · строки 163–181

```
165 Записывает в bSendAudioOnlyIfReceiversConnected значение InMediaOutput.bSendAudioOnlyIfReceiversConnected
167 Если (GEngine && InMediaOutput.bOutputAudio)
169   Объявляет — UMediaIOCoreSubsystem::FCreateAudioOutputArgs Args;
170   Записывает в Args.NumOutputChannels значение static_cast<int32>(InMediaOutput.NumOutputAudioChannels)
171   Записывает в Args.TargetFrameRate значение InMediaOutput.FrameRate
172   Записывает в Args.MaxSampleLatency значение Align(InMediaOutput.AudioBufferSize, 4)
173   Записывает в Args.OutputSampleRate значение static_cast<uint32>(InMediaOutput.AudioSampleRate)
174   Записывает в Args.AudioDeviceHandle значение InAudioDeviceHandle
175   Записывает в AudioOutput значение GEngine->GetEngineSubsystem<UMediaIOCoreSubsystem>()->CreateAudioOutput(Args)
176   Возвращает AudioOutput.IsValid()
179 Вызывает AudioOutput.Reset()
180 Возвращает false
```

<a id="sym-461520"></a>

## UNDIMediaCapture::FNDICaptureInstance::FAudioFrameBuffer::FAudioFrameBuffer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 187 · function

```
UNDIMediaCapture::FNDICaptureInstance::FAudioFrameBuffer::FAudioFrameBuffer(int32 InNumSamples)
```

Передаёт управление Data.Reset с аргументами InNumSamples. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает Data.Reset(InNumSamples)
```

<a id="sym-461521"></a>

## UNDIMediaCapture::FNDICaptureInstance::FAudioFrameBuffer::Reset

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 192 · function

```
float * UNDIMediaCapture::FNDICaptureInstance::FAudioFrameBuffer::Reset(int32 InNumSamples)
```

AST · строки 192–196

```
194 Вызывает Data.Reset(InNumSamples)
195 Возвращает Data.GetData()
```

<a id="sym-461522"></a>

## UNDIMediaCapture::FNDICaptureInstance::GetNextAudioFrameBuffer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 199 · function

```
float * UNDIMediaCapture::FNDICaptureInstance::GetNextAudioFrameBuffer(int32 InNumSamples)
```

AST · строки 199–216

```
202 Операция — AudioFrameBufferCurrentIndex++
203 Если (AudioFrameBufferCurrentIndex >= AudioFrameBuffers.Num())
205   Записывает в AudioFrameBufferCurrentIndex значение 0
209 Если (!AudioFrameBuffers[AudioFrameBufferCurrentIndex].IsValid())
211   Записывает в AudioFrameBuffers[AudioFrameBufferCurrentIndex] значение MakeUnique<FAudioFrameBuffer>(InNumSamples)
215 Возвращает AudioFrameBuffers[AudioFrameBufferCurrentIndex]->Reset(InNumSamples)
```

<a id="sym-461523"></a>

## UNDIMediaCapture::FNDICaptureInstance::OutputAudio

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 218 · function

```
void UNDIMediaCapture::FNDICaptureInstance::OutputAudio(int64 InTimeCode)
```

AST · строки 218–255

```
220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNDIMediaCapture::OutputAudio)
223 Объявляет — const TSharedPtr<FMediaIOAudioOutput> LocalAudioOutput = AudioOutput;
224 Если (!LocalAudioOutput)
226   Завершает вызов без значения
230 Объявляет — TArray<float> InterleavedAudioBuffer = LocalAudioOutput->GetAllAudioSamples<float>();
232 Если (!Sender || (bSendAudioOnlyIfReceiversConnected && NDILib->send_get_no_connections(Sender, 0) <= 0))
234   Завершает вызов без значения
238 Объявляет — const int32 NumChannels = LocalAudioOutput->NumOutputChannels;
239 Объявляет — const int32 NumSamples = InterleavedAudioBuffer.Num();
240 Объявляет — const int32 NumSamplesPerChannel = InterleavedAudioBuffer.Num() / NumChannels;
242 Объявляет — NDIlib_audio_frame_interleaved_32f_t NDI_interleaved_audio_frame;
243 Записывает в NDI_interleaved_audio_frame.timecode значение InTimeCode
244 Записывает в NDI_interleaved_audio_frame.sample_rate значение LocalAudioOutput->OutputSampleRate
245 Записывает в NDI_interleaved_audio_frame.no_channels значение NumChannels
246 Записывает в NDI_interleaved_audio_frame.no_samples значение NumSamplesPerChannel
247 Записывает в NDI_interleaved_audio_frame.p_data значение InterleavedAudioBuffer.GetData()
249 Объявляет — NDIlib_audio_frame_v2_t NDI_audio_frame;
250 Записывает в NDI_audio_frame.p_data значение GetNextAudioFrameBuffer(NumSamples)
251 Записывает в NDI_audio_frame.channel_stride_in_bytes значение (NumSamplesPerChannel) * sizeof(float)
253 Вызывает NDILib->util_audio_from_interleaved_32f_v2(&NDI_interleaved_audio_frame, &NDI_audio_frame)
254 Вызывает NDILib->send_send_audio_v2(Sender, &NDI_audio_frame)
```

<a id="sym-461524"></a>

## UNDIMediaCapture::~UNDIMediaCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 285 · function

```
UNDIMediaCapture::~UNDIMediaCapture()
```

AST · строки 285–288

```
287 Операция — delete CaptureInstance
```

<a id="sym-461525"></a>

## ConvertToNDITimeCode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 290 · function

```
int64_t ConvertToNDITimeCode(const FTimecode & InTimecode,const FFrameRate & InFrameRate)
```

AST · строки 290–321

```
293 Если (InTimecode.bDropFrameFormat)
298   Объявляет — const FTimespan TimeSpan = InTimecode.ToTimespan(InFrameRate);
301   Операция — static_assert(ETimespan::NanosecondsPerTick == 100);
302   Возвращает TimeSpan.GetTicks()
304 Иначе
308   Объявляет — static const int64_t NanosecondsPerTick = 100;
309   Объявляет — static const int64_t TicksPerSecond = 1000000000 / NanosecondsPerTick;
310   Объявляет — static const int64_t TicksPerMinute = TicksPerSecond * 60;
311   Объявляет — static const int64_t TicksPerHour = TicksPerMinute * 60;
313   Объявляет — const double FramesPerSecond = InFrameRate.AsDecimal();
314   Объявляет — const int64_t TicksPerFrame = static_cast<int64_t>(static_cast<double>(TicksPerSecond) / FramesPerSecond);
316   Возвращает InTimecode.Frames * TicksPerFrame + InTimecode.Seconds * TicksPerSecond + InTimecode.Minutes * TicksPerMinute + InTimecode.Hours * TicksPerHour
```

<a id="sym-461526"></a>

## UNDIMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 323 · function

```
void UNDIMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 323–327

```
325 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNDIMediaCapture::OnFrameCaptured_RenderingThread)
326 Вызывает OnFrameCapturedImpl(InBaseData, InBuffer, Width, Height, BytesPerRow)
```

<a id="sym-461527"></a>

## UNDIMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 329 · function

```
void UNDIMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

AST · строки 329–333

```
331 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNDIMediaCapture::OnFrameCaptured_AnyThread)
332 Вызывает OnFrameCapturedImpl(InBaseData, InResourceData.Buffer, InResourceData.Width, InResourceData.Height, InResourceData.BytesPerRow)
```

<a id="sym-461528"></a>

## UNDIMediaCapture::OnFrameCapturedImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 335 · function

```
void UNDIMediaCapture::OnFrameCapturedImpl(const FCaptureBaseData & InBaseData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 335–391

```
337 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
339 Если (CaptureInstance && CaptureInstance->Sender)
341   Объявляет — NDIlib_video_frame_v2_t NDI_video_frame;
345   Объявляет — const bool bIsRGBA = CaptureInstance->OutputType == EMediaIOOutputType::FillAndKey ? true : false;
348   Если (BytesPerRow == 0)
350     Записывает в BytesPerRow значение Width * 4
354   Записывает в NDI_video_frame.xres значение bIsRGBA ? Width : Width * 2
355   Записывает в NDI_video_frame.yres значение Height
356   Записывает в NDI_video_frame.FourCC значение bIsRGBA ? NDIlib_FourCC_type_BGRA : NDIlib_FourCC_type_UYVY
357   Записывает в NDI_video_frame.p_data значение static_cast<uint8_t*>(InBuffer)
358   Записывает в NDI_video_frame.line_stride_in_bytes значение BytesPerRow
359   Записывает в NDI_video_frame.frame_rate_D значение CaptureInstance->FrameRate.Denominator
360   Записывает в NDI_video_frame.frame_rate_N значение CaptureInstance->FrameRate.Numerator
361   Записывает в NDI_video_frame.timecode значение ConvertToNDITimeCode(InBaseData.SourceFrameTimecode, InBaseData.SourceFrameTimecodeFramerate)
363   Вызывает CaptureInstance->OutputAudio(NDI_video_frame.timecode)
365   Если (CaptureInstance->bAsyncSend)
372     Объявляет — FNDICaptureInstance::FVideoFrameBuffer* VideoFrameBuffer = CaptureInstance->GetNextVideoFrameBuffer(Height, BytesPerRow);
374     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNDIMediaCapture::CopyVideoFrameBuffer)
375     Вызывает FMemory::Memcpy(VideoFrameBuffer->GetData(), InBuffer, Height * BytesPerRow)
378     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NDIlib_send_send_video_async_v2)
379     Записывает в NDI_video_frame.p_data значение VideoFrameBuffer->GetData()
380     Вызывает CaptureInstance->NDILib->send_send_video_async_v2(CaptureInstance->Sender, &NDI_video_frame)
383   Иначе
386     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NDIlib_send_send_video_v2)
387     Записывает в NDI_video_frame.p_data значение static_cast<uint8_t*>(InBuffer)
388     Вызывает CaptureInstance->NDILib->send_send_video_v2(CaptureInstance->Sender, &NDI_video_frame)
```

<a id="sym-461529"></a>

## UNDIMediaCapture::InitializeCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 393 · function

```
bool UNDIMediaCapture::InitializeCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 393–396

```
395 Возвращает true
```

<a id="sym-461530"></a>

## UNDIMediaCapture::PostInitializeCaptureViewport

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 398 · function

```
bool UNDIMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 398–407

```
400 Объявляет — const bool bSuccess = StartNewCapture();
401 Если (bSuccess)
403   Вызывает UE_LOGF(LogNDIMedia, Log, "Media Capture Started: Scene Viewport (%d x %d).", InSceneViewport->GetSize().X, InSceneViewport->GetSize().Y)
406 Возвращает bSuccess
```

<a id="sym-461531"></a>

## UNDIMediaCapture::PostInitializeCaptureRenderTarget

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 409 · function

```
bool UNDIMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 409–418

```
411 Объявляет — const bool bSuccess = StartNewCapture();
412 Если (bSuccess)
414   Вызывает UE_LOGF(LogNDIMedia, Log, "Media Capture Started: Render Target (%d x %d).", InRenderTarget->SizeX, InRenderTarget->SizeY)
417 Возвращает bSuccess
```

<a id="sym-461532"></a>

## UNDIMediaCapture::PostInitializeCaptureRHIResource

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 420 · function

```
bool UNDIMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

AST · строки 420–429

```
422 Объявляет — const bool bSuccess = StartNewCapture();
423 Если (bSuccess)
425   Вызывает UE_LOGF(LogNDIMedia, Log, "Media Capture Started: Render Target (%d x %d).", InResourceDescription.ResourceSize.X, InResourceDescription.ResourceSize.Y)
428 Возвращает bSuccess
```

<a id="sym-461533"></a>

## UNDIMediaCapture::PostInitializeCaptureMediaTexture

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 431 · function

```
bool UNDIMediaCapture::PostInitializeCaptureMediaTexture(UMediaTexture * InMediaTexture)
```

AST · строки 431–440

```
433 Объявляет — const bool bSuccess = StartNewCapture();
434 Если (bSuccess)
436   Вызывает UE_LOGF(LogNDIMedia, Log, "Media Capture Started: Media Texture (%d x %d).", InMediaTexture->GetWidth(), InMediaTexture->GetHeight())
439 Возвращает bSuccess
```

<a id="sym-461534"></a>

## UNDIMediaCapture::UpdateAudioDeviceImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 442 · function

```
bool UNDIMediaCapture::UpdateAudioDeviceImpl(const FAudioDeviceHandle & InAudioDeviceHandle)
```

AST · строки 442–453

```
444 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
445 Если (CaptureInstance)
447   Если (const UNDIMediaOutput* NdiMediaOutput = Cast<UNDIMediaOutput>(MediaOutput))
449     Возвращает CaptureInstance->UpdateAudioOutput(InAudioDeviceHandle, *NdiMediaOutput)
452 Возвращает false
```

<a id="sym-461535"></a>

## UNDIMediaCapture::StopCaptureImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 455 · function

```
void UNDIMediaCapture::StopCaptureImpl(bool)
```

AST · строки 455–463

```
457 Вызывает TRACE_BOOKMARK(TEXT("NDIMediaCapture::StopCapture"))
459 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
461 Операция — delete CaptureInstance
462 Записывает в CaptureInstance значение nullptr
```

<a id="sym-461536"></a>

## UNDIMediaCapture::SupportsAnyThreadCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 465 · function

```
bool UNDIMediaCapture::SupportsAnyThreadCapture() const
```

AST · строки 465–475

```
467 Ветка препроцессора — #if PLATFORM_MAC
471   Возвращает false
472   Ветка препроцессора — #else // PLATFORM_MAC
473     Возвращает true
```

<a id="sym-461537"></a>

## UNDIMediaCapture::ShouldAutoRecordCaptureStartedEvent

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 479 · function

```
bool UNDIMediaCapture::ShouldAutoRecordCaptureStartedEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 479–483

```
482 Возвращает false
```

<a id="sym-461538"></a>

## UNDIMediaCapture::GetAnalyticsEventPrefix

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 485 · function

```
FString UNDIMediaCapture::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.NDI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает TEXT("MediaFramework.NDI")
```

<a id="sym-461539"></a>

## UNDIMediaCapture::StartNewCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaCapture.cpp, строка 491 · function

```
bool UNDIMediaCapture::StartNewCapture()
```

AST · строки 491–524

```
493 Вызывает TRACE_BOOKMARK(TEXT("NDIMediaCapture::StartNewCapture"))
495 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
497 Операция — delete CaptureInstance
498 Записывает в CaptureInstance значение nullptr
500 Если (const UNDIMediaOutput* NDIMediaOutput = Cast<UNDIMediaOutput>(MediaOutput))
502   Записывает в CaptureInstance значение new FNDICaptureInstance(FNDIMediaModule::GetNDIRuntimeLibrary(), *NDIMediaOutput)
505   Если (CaptureInstance->Sender)
507     Вызывает CaptureInstance->UpdateAudioOutput(AudioDeviceHandle, *NDIMediaOutput)
508     Вызывает SetState(EMediaCaptureState::Capturing)
510     Ветка препроцессора — #if WITH_EDITOR
511       Вызывает RecordCaptureStartedEvent()
514     Возвращает true
517 Иначе
519   Вызывает UE_LOGF(LogNDIMedia, Error, "Internal Error: Media Capture's associated Media Output is not of type \"UNDIMediaOutput\".")
523 Возвращает false
```

<a id="sym-461540"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNDIMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-461541"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogNDIMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-461542"></a>

## FNDIMediaRuntimeLibrary::FNDIMediaRuntimeLibrary

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 25 · function

```
FNDIMediaRuntimeLibrary::FNDIMediaRuntimeLibrary(const FString & InLibraryPath)
```

AST · строки 25–79

```
27 Записывает в LibraryPath значение InLibraryPath
29 Если (LibraryPath.IsEmpty())
31   Вызывает UE_LOGF(LogNDIMedia, Error, "Unable to load NDI runtime library: Specified Path is empty.")
32   Завершает вызов без значения
35 Объявляет — const FString LibraryDirectory = FPaths::GetPath(LibraryPath);
36 Вызывает FPlatformProcess::PushDllDirectory(*LibraryDirectory)
37 Записывает в LibHandle значение FPlatformProcess::GetDllHandle(*LibraryPath)
38 Вызывает FPlatformProcess::PopDllDirectory(*LibraryDirectory)
40 Если (LibHandle)
42   Операция — typedef const NDIlib_v5* (*NDIlib_v5_load_ptr)(void);
43   Если (const NDIlib_v5_load_ptr NDILib_v5_load = reinterpret_cast<NDIlib_v5_load_ptr>(FPlatformProcess::GetDllExport(LibHandle, TEXT("NDIlib_v5_load"))))
45     Записывает в Lib значение NDILib_v5_load()
46     Если (Lib != nullptr)
49       Если (Lib->initialize())
51         Вызывает UE_LOGF(LogNDIMedia, Log, "NDI runtime library loaded and initialized: \"%ls\".", *LibraryPath)
53       Иначе
55         Записывает в Lib значение nullptr
56         Вызывает UE_LOGF(LogNDIMedia, Error, "Unable to initialize NDI library from \"%ls\".", *LibraryPath)
59     Иначе
61       Вызывает UE_LOGF(LogNDIMedia, Error, "Unable to load NDI runtime library interface via \"NDIlib_v5_load\" from \"%ls\".", *LibraryPath)
64   Иначе
66     Вызывает UE_LOGF(LogNDIMedia, Error, "Unable to load NDI runtime library entry point: \"NDIlib_v5_load\" from \"%ls\".", *LibraryPath)
69 Иначе
71   Вызывает UE_LOGF(LogNDIMedia, Error, "Unable to load NDI runtime library: \"%ls\".", *LibraryPath)
74 Если (Lib == nullptr && LibHandle != nullptr)
76   Вызывает FPlatformProcess::FreeDllHandle(LibHandle)
77   Записывает в LibHandle значение nullptr
```

<a id="sym-461543"></a>

## FNDIMediaRuntimeLibrary::~FNDIMediaRuntimeLibrary

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 81 · function

```
FNDIMediaRuntimeLibrary::~FNDIMediaRuntimeLibrary()
```

AST · строки 81–94

```
83 Если (Lib != nullptr)
86   Вызывает Lib->destroy()
90 Если (LibHandle != nullptr)
92   Вызывает FPlatformProcess::FreeDllHandle(LibHandle)
```

<a id="sym-461544"></a>

## FNDIMediaModule::StartupModule

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 96 · function

```
void FNDIMediaModule::StartupModule()
```

AST с фрагментами · строки 96–129

```
99 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
100 Вызывает SupportedPlatforms.Add(TEXT("Mac"))
101 Вызывает SupportedPlatforms.Add(TEXT("Linux"))
104 Вызывает SupportedUriSchemes.Add(TEXT("ndi"))
106 Ветка препроцессора — #if UE_EDITOR
107   Если (UNDIMediaSettings* Settings = GetMutableDefault<UNDIMediaSettings>())
109     Вызывает Settings->OnSettingChanged().AddRaw(this, &FNDIMediaModule::OnNDIMediaSettingsChanged)
114 Если (IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media"))
116   Вызывает MediaModule->RegisterPlayerFactory(*this)
119 Если (!LoadModuleDependencies())
121   Вызывает UE_LOG(LogNDIMedia, Error, TEXT("Unable to load \"" NDILIB_LIBRARY_NAME "\" from the specified location(s)."))
122   Завершает вызов без значения
125 Записывает в DeviceProvider значение MakeShared<FNDIDeviceProvider>()
126 Вызывает IMediaIOCoreModule::Get().RegisterDeviceProvider(DeviceProvider.Get())
128 Записывает в StreamReceiverManager значение MakeShared<FNDIStreamReceiverManager>()
```

<a id="sym-461545"></a>

## FNDIMediaModule::ShutdownModule

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 131 · function

```
void FNDIMediaModule::ShutdownModule()
```

AST · строки 131–156

```
133 Ветка препроцессора — #if UE_EDITOR
134   Если (UObjectInitialized())
136     Объявляет — UNDIMediaSettings* Settings = GetMutableDefault<UNDIMediaSettings>();
137     Вызывает Settings->OnSettingChanged().RemoveAll(this)
142 Если (IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media"))
144   Вызывает MediaModule->UnregisterPlayerFactory(*this)
147 Если (IMediaIOCoreModule::IsAvailable())
149   Вызывает IMediaIOCoreModule::Get().UnregisterDeviceProvider(DeviceProvider.Get())
151 Вызывает DeviceProvider.Reset()
153 Вызывает StreamReceiverManager.Reset()
155 Вызывает NDILib.Reset()
```

<a id="sym-461546"></a>

## FNDIMediaModule::GetFindInstance

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 158 · function

```
TSharedPtr<FNDISourceFinder> FNDIMediaModule::GetFindInstance()
```

AST · строки 158–169

```
160 Если (!FindInstance)
162   Записывает в FindInstance значение MakeShared<FNDISourceFinder>(NDILib)
164 Иначе
166   Вызывает FindInstance->Validate(NDILib)
168 Возвращает FindInstance
```

<a id="sym-461547"></a>

## FNDIMediaModule::CanPlayUrl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 171 · function

```
bool FNDIMediaModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 171–174

```
173 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-461548"></a>

## FNDIMediaModule::GetPlayabilityConfidenceScore

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 176 · function

```
int32 FNDIMediaModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 176–203

```
178 Объявляет — FString Scheme;
179 Объявляет — FString Location;
182 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
184   Если (OutErrors != nullptr)
186     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
189   Возвращает 0
192 Если (!SupportedUriSchemes.Contains(Scheme))
194   Если (OutErrors != nullptr)
196     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
199   Возвращает 0
202 Возвращает 100
```

<a id="sym-461549"></a>

## FNDIMediaModule::CreatePlayer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 205 · function

```
TSharedPtr<IMediaPlayer> FNDIMediaModule::CreatePlayer(IMediaEventSink & InEventSink)
```

AST · строки 205–208

```
207 Возвращает MakeShared<FNDIMediaStreamPlayer>(InEventSink)
```

<a id="sym-461550"></a>

## FNDIMediaModule::GetDisplayName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 210 · function

```
FText FNDIMediaModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerFactory_DisplayName", "NDI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает LOCTEXT("MediaPlayerFactory_DisplayName", "NDI")
```

<a id="sym-461551"></a>

## FNDIMediaModule::GetPlayerName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 215 · function

```
FName FNDIMediaModule::GetPlayerName() const
```

AST · строки 215–219

```
217 Объявляет — static FName PlayerName(TEXT("NDIMedia"));
218 Возвращает PlayerName
```

<a id="sym-461552"></a>

## FNDIMediaModule::GetPlayerPluginGUID

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 223 · function

```
FGuid FNDIMediaModule::GetPlayerPluginGUID() const
```

AST · строки 223–226

```
225 Возвращает PlayerPluginGUID
```

<a id="sym-461553"></a>

## FNDIMediaModule::GetSupportedPlatforms

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 228 · function

```
const TArray<FString> & FNDIMediaModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 228–231

```
230 Возвращает SupportedPlatforms
```

<a id="sym-461554"></a>

## FNDIMediaModule::SupportsFeature

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 233 · function

```
bool FNDIMediaModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 233–238

```
235 Возвращает Feature == EMediaFeature::AudioSamples || Feature == EMediaFeature::MetadataTracks || Feature == EMediaFeature::VideoSamples
```

<a id="sym-461555"></a>

## UE::NDIMedia::Private::GetRuntimeLibraryFullPath

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 245 · function

```
FString UE::NDIMedia::Private::GetRuntimeLibraryFullPath(bool bInUseBundled=true,const FString & InPathOverride=FString ())
```

AST · строки 245–266

```
247 Объявляет — FString LibraryPath;
249 Если (bInUseBundled)
251   Записывает в LibraryPath значение FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NDIMedia"))->GetBaseDir(), TEXT("Binaries"), TEXT("ThirdParty"))
252   Ветка препроцессора — #if PLATFORM_WINDOWS
253     Записывает в LibraryPath значение FPaths::Combine(LibraryPath, TEXT("Win64"))
254     Ветка препроцессора — #elif PLATFORM_MAC
255       Записывает в LibraryPath значение FPaths::Combine(LibraryPath, TEXT("Mac"))
256       Ветка препроцессора — #elif PLATFORM_LINUX
257         Записывает в LibraryPath значение FPaths::Combine(LibraryPath, TEXT("Linux"))
260 Иначе
262   Записывает в LibraryPath значение !InPathOverride.IsEmpty() ? InPathOverride : FPlatformMisc::GetEnvironmentVariable(DefaultVariableName)
265 Возвращает FPaths::Combine(LibraryPath, DefaultLibraryName)
```

<a id="sym-461556"></a>

## UE::NDIMedia::Private::UpdateLibraryFullPath

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 268 · function

```
void UE::NDIMedia::Private::UpdateLibraryFullPath(UNDIMediaSettings * InSettings,const TSharedPtr<FNDIMediaRuntimeLibrary> & InNDILib)
```

AST · строки 268–281

```
270 Если (InSettings)
272   Если (InNDILib.IsValid() && InNDILib->IsLoaded())
274     Записывает в InSettings->LibraryFullPath значение InNDILib->LibraryPath
276   Иначе
278     Вызывает InSettings->LibraryFullPath.Reset()
```

<a id="sym-461557"></a>

## FNDIMediaModule::LoadModuleDependencies

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 284 · function

```
bool FNDIMediaModule::LoadModuleDependencies()
```

AST · строки 284–306

```
286 Объявляет — UNDIMediaSettings* Settings = GetMutableDefault<UNDIMediaSettings>();
288 Объявляет — using namespace UE::NDIMedia::Private;
289 Объявляет — FString LibraryPath = GetRuntimeLibraryFullPath(Settings->bUseBundledLibrary, Settings->LibraryDirectoryOverride);
291 Записывает в NDILib значение MakeShared<FNDIMediaRuntimeLibrary>(LibraryPath)
292 Объявляет — bool bIsLoaded = NDILib.IsValid() && NDILib->IsLoaded();
295 Если (!bIsLoaded && !Settings->bUseBundledLibrary)
297   Записывает в LibraryPath значение GetRuntimeLibraryFullPath()
298   Вызывает UE_LOGF(LogNDIMedia, Warning, "Falling back to bundled NDI runtime library: \"%ls\".", *LibraryPath)
299   Записывает в NDILib значение MakeShared<FNDIMediaRuntimeLibrary>(LibraryPath)
300   Записывает в bIsLoaded значение NDILib.IsValid() && NDILib->IsLoaded()
303 Вызывает UpdateLibraryFullPath(Settings, NDILib)
305 Возвращает bIsLoaded
```

<a id="sym-461558"></a>

## FNDIMediaModule::OnNDIMediaSettingsChanged

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 309 · function

```
void FNDIMediaModule::OnNDIMediaSettingsChanged(UObject * InSettings,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 309–326

```
311 Объявляет — const UNDIMediaSettings* NDIMediaSettings = Cast<UNDIMediaSettings>(InSettings);
312 Если (!NDIMediaSettings)
314   Завершает вызов без значения
317 Объявляет — const FName Name = InPropertyChangedEvent.GetPropertyName();
319 Объявляет — static const FName bUseBundledLibraryName = GET_MEMBER_NAME_CHECKED(UNDIMediaSettings, bUseBundledLibrary);
320 Объявляет — static const FName LibraryDirectoryOverrideName = GET_MEMBER_NAME_CHECKED(UNDIMediaSettings, LibraryDirectoryOverride);
322 Если (Name == bUseBundledLibraryName || Name == LibraryDirectoryOverrideName)
324   Вызывает OnRuntimeLibrarySettingsChanged(NDIMediaSettings)
```

<a id="sym-461559"></a>

## FNDIMediaModule::OnRuntimeLibrarySettingsChanged

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.cpp, строка 328 · function

```
void FNDIMediaModule::OnRuntimeLibrarySettingsChanged(const UNDIMediaSettings * InSettings)
```

AST · строки 328–355

```
330 Объявляет — using namespace UE::NDIMedia::Private;
331 Объявляет — const FString NewLibraryPath = GetRuntimeLibraryFullPath(InSettings->bUseBundledLibrary, InSettings->LibraryDirectoryOverride);
333 Если (!NDILib || NDILib->LibraryPath != NewLibraryPath)
335   Объявляет — const TSharedPtr<FNDIMediaRuntimeLibrary> NewNDILib = MakeShared<FNDIMediaRuntimeLibrary>(NewLibraryPath);
336   Если (NewNDILib && NewNDILib->IsLoaded())
338     Записывает в NDILib значение NewNDILib
339     Вызывает UpdateLibraryFullPath(GetMutableDefault<UNDIMediaSettings>(), NDILib)
341   Иначе
341     Если (NDILib && NDILib->IsLoaded())
343       Вызывает UE_LOGF(LogNDIMedia, Log, "Keeping current NDI runtime library: \"%ls\".", *NDILib->LibraryPath)
345     Иначе
347       Вызывает UE_LOGF(LogNDIMedia, Error, "No NDI runtime library could be loaded.")
348       Вызывает UpdateLibraryFullPath(GetMutableDefault<UNDIMediaSettings>(), NDILib)
351 Иначе
353   Вызывает UE_LOGF(LogNDIMedia, Log, "NDI runtime library already loaded: \"%ls\".", *NewLibraryPath)
```

<a id="sym-461560"></a>

## FNDIMediaRuntimeLibrary::FNDIMediaRuntimeLibrary

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 24 · prototype

```
FNDIMediaRuntimeLibrary::FNDIMediaRuntimeLibrary(const FString & InLibraryPath)
```

[Разбор связанной реализации](symbols-0462.md#sym-461542)

<a id="sym-461561"></a>

## FNDIMediaRuntimeLibrary::~FNDIMediaRuntimeLibrary

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 25 · prototype

```
FNDIMediaRuntimeLibrary::~FNDIMediaRuntimeLibrary()
```

[Разбор связанной реализации](symbols-0462.md#sym-461543)

<a id="sym-461562"></a>

## FNDIMediaRuntimeLibrary::IsLoaded

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 27 · function

```
bool FNDIMediaRuntimeLibrary::IsLoaded() const
```

Результат определяет оператор != для левого операнда Lib и правого операнда nullptr.

AST · строки 27–30

```
29 Возвращает Lib != nullptr
```

<a id="sym-461563"></a>

## FNDIMediaModule::StartupModule

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 49 · prototype

```
void FNDIMediaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0462.md#sym-461544)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-461564"></a>

## FNDIMediaModule::ShutdownModule

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 50 · prototype

```
void FNDIMediaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0462.md#sym-461545)

<a id="sym-461565"></a>

## FNDIMediaModule::Get

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 53 · function

```
FNDIMediaModule * FNDIMediaModule::Get()
```

AST · строки 53–56

```
55 Возвращает FModuleManager::GetModulePtr<FNDIMediaModule>(TEXT("NDIMedia"))
```

<a id="sym-461566"></a>

## FNDIMediaModule::GetNDIRuntimeLibrary

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 62 · function

```
TSharedPtr<FNDIMediaRuntimeLibrary> FNDIMediaModule::GetNDIRuntimeLibrary()
```

AST · строки 62–69

```
64 Если (FNDIMediaModule* NDIMediaModule = FNDIMediaModule::Get())
66   Возвращает NDIMediaModule->NDILib
68 Возвращает nullptr
```

<a id="sym-461567"></a>

## FNDIMediaModule::GetFindInstance

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 72 · prototype

```
TSharedPtr<FNDISourceFinder> FNDIMediaModule::GetFindInstance()
```

[Разбор связанной реализации](symbols-0462.md#sym-461546)

Комментарий исходника

```
Returns NDI source find instance.
```

<a id="sym-461568"></a>

## FNDIMediaModule::GetDeviceProvider

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 75 · function

```
TSharedPtr<FNDIDeviceProvider> FNDIMediaModule::GetDeviceProvider() const
```

AST · строки 75–78

```
77 Возвращает DeviceProvider
```

<a id="sym-461569"></a>

## FNDIMediaModule::GetStreamReceiverManager

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 81 · function

```
FNDIStreamReceiverManager & FNDIMediaModule::GetStreamReceiverManager() const
```

Границы Ctags · строки 81–84

```
83 Возвращает *StreamReceiverManager
```

<a id="sym-461570"></a>

## FNDIMediaModule::CanPlayUrl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 87 · prototype

```
bool FNDIMediaModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461547)

Комментарий исходника

```
~ Begin IMediaPlayerFactory
```

<a id="sym-461571"></a>

## FNDIMediaModule::GetPlayabilityConfidenceScore

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 88 · prototype

```
int32 FNDIMediaModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461548)

<a id="sym-461572"></a>

## FNDIMediaModule::CreatePlayer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 89 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FNDIMediaModule::CreatePlayer(IMediaEventSink & InEventSink)
```

Реализация для этой записи пока не установлена.

<a id="sym-461573"></a>

## FNDIMediaModule::GetDisplayName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 90 · prototype

```
FText FNDIMediaModule::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461550)

<a id="sym-461574"></a>

## FNDIMediaModule::GetPlayerName

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 91 · prototype

```
FName FNDIMediaModule::GetPlayerName() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461551)

<a id="sym-461575"></a>

## FNDIMediaModule::GetPlayerPluginGUID

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 92 · prototype

```
FGuid FNDIMediaModule::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461552)

<a id="sym-461576"></a>

## FNDIMediaModule::GetSupportedPlatforms

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 93 · prototype

```
const TArray<FString> & FNDIMediaModule::GetSupportedPlatforms() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461553)

<a id="sym-461577"></a>

## FNDIMediaModule::SupportsFeature

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 94 · prototype

```
bool FNDIMediaModule::SupportsFeature(EMediaFeature Feature) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461554)

<a id="sym-461578"></a>

## FNDIMediaModule::LoadModuleDependencies

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 100 · prototype

```
bool FNDIMediaModule::LoadModuleDependencies()
```

[Разбор связанной реализации](symbols-0462.md#sym-461557)

<a id="sym-461579"></a>

## FNDIMediaModule::OnNDIMediaSettingsChanged

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 103 · prototype

```
void FNDIMediaModule::OnNDIMediaSettingsChanged(UObject * InSettings,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0462.md#sym-461558)

<a id="sym-461580"></a>

## FNDIMediaModule::OnRuntimeLibrarySettingsChanged

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaModule.h, строка 104 · prototype

```
void FNDIMediaModule::OnRuntimeLibrarySettingsChanged(const UNDIMediaSettings * InSettings)
```

[Разбор связанной реализации](symbols-0462.md#sym-461559)

<a id="sym-461581"></a>

## UNDIMediaOutput::UNDIMediaOutput

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 9 · function

```
UNDIMediaOutput::UNDIMediaOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer) , DesiredSize(0,0)
12 Пустое тело функции.
```

<a id="sym-461582"></a>

## UNDIMediaOutput::Validate

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 15 · function

```
bool UNDIMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 15–29

```
17 Если (!Super::Validate(OutFailureReason))
19   Возвращает false
22 Если (GetRequestedPixelFormat() != PF_B8G8R8A8 )
24   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't validate MediaOutput '%s'. Only Supported format is RTF RGBA8 (PF_B8G8R8A8)"), *GetName())
25   Возвращает false
28 Возвращает true
```

<a id="sym-461583"></a>

## UNDIMediaOutput::GetRequestedSize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 31 · function

```
FIntPoint UNDIMediaOutput::GetRequestedSize() const
```

AST · строки 31–34

```
33 Возвращает (bOverrideDesiredSize) ? DesiredSize : UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-461584"></a>

## UNDIMediaOutput::GetRequestedPixelFormat

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 36 · function

```
EPixelFormat UNDIMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 36–39

```
38 Возвращает PF_B8G8R8A8
```

<a id="sym-461585"></a>

## UNDIMediaOutput::GetConversionOperation

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 41 · function

```
EMediaCaptureConversionOperation UNDIMediaOutput::GetConversionOperation(EMediaCaptureSourceType) const
```

AST · строки 41–58

```
43 Если (OutputType == EMediaIOOutputType::Fill)
45   Возвращает EMediaCaptureConversionOperation::RGBA8_TO_YUV_8BIT
47 Иначе
47   Если (OutputType == EMediaIOOutputType::FillAndKey && bInvertKeyOutput)
52     Возвращает EMediaCaptureConversionOperation::INVERT_ALPHA
54   Иначе
56     Возвращает EMediaCaptureConversionOperation::NONE
```

<a id="sym-461586"></a>

## UNDIMediaOutput::GetDescriptionString

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 61 · function

```
FString UNDIMediaOutput::GetDescriptionString() const
```

AST · строки 61–69

```
63 Объявляет — const FIntPoint Size = GetRequestedSize();
64 Возвращает FString::Format(TEXT("{0}x{1} {2} fps {3}"), { Size.X, Size.Y, FString::SanitizeFloat(FrameRate.AsDecimal()), StaticEnum<ENDIMediaOutputPixelFormat>()->GetDisplayNameTextByValue(static_cast<int64>(DesiredPixelFormat)).ToString() })
```

<a id="sym-461587"></a>

## UNDIMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 71 · function

```
void UNDIMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 71–95

```
73 Операция — #define LOCTEXT_NAMESPACE "NDIMediaOutput"
74 Объявляет — const FNumberFormattingOptions NumberFormat = FNumberFormattingOptions() .DefaultNoGrouping();
77 Объявляет — const FText ConfigHeader = LOCTEXT("MediaConfigurationHeader", "Media Configuration");
79 Объявляет — const FIntPoint Size = GetRequestedSize();
80 Объявляет — const FText ResolutionText = FText::Format(LOCTEXT("ResolutionFormat", "{0}x{1}"), FText::AsNumber(Size.X, &NumberFormat), FText::AsNumber(Size.Y, &NumberFormat));
81 Объявляет — const FText FramerateText = FText::Format(LOCTEXT("FramerateFormat", "{0} fps"), FText::AsNumber(FrameRate.AsDecimal()));
82 Объявляет — const FText PixelFormatText = StaticEnum<ENDIMediaOutputPixelFormat>()->GetDisplayNameTextByValue(static_cast<int64>(DesiredPixelFormat));
84 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("ResolutionLabel", "Resolution"), ResolutionText))
85 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("FramerateLabel", "Framerate"), FramerateText))
86 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("PixelFormatLabel", "Pixel Format"), PixelFormatText))
88 Объявляет — const FText AdditionalHeader = LOCTEXT("AdditionalSettingsHeader", "Additional Settings");
89 Объявляет — const FText DisabledText = LOCTEXT("Disabled", "Disabled");
90 Объявляет — const FText AudioText = FText::Format(LOCTEXT("AudioFormat", "{0} channels, {1} sample rate"), FText::AsNumber(NumOutputAudioChannels), UEnum::GetDisplayValueAsText(AudioSampleRate));
93 Вызывает OutInfoElements.Add(FInfoElement(AdditionalHeader, LOCTEXT("AudioLabel", "Audio"), bOutputAudio ? AudioText : DisabledText))
94 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-461588"></a>

## UNDIMediaOutput::CreateMediaCaptureImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaOutput.cpp, строка 98 · function

```
UMediaCapture * UNDIMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 98–107

```
100 Объявляет — UMediaCapture* Result = NewObject<UNDIMediaCapture>();
101 Если (Result)
103   Вызывает UE_LOGF(LogNDIMedia, Log, "Created NDI Media Capture")
104   Вызывает Result->SetMediaOutput(this)
106 Возвращает Result
```

<a id="sym-461589"></a>

## UNDIMediaSettings::UNDIMediaSettings

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSettings.cpp, строка 7 · function

```
UNDIMediaSettings::UNDIMediaSettings()
```

AST · строки 7–11

```
9 Записывает в CategoryName значение TEXT("Plugins")
10 Записывает в SectionName значение TEXT("NDI Media")
```

<a id="sym-461590"></a>

## UNDIMediaSettings::GetNDILibRedistUrl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSettings.cpp, строка 13 · function

```
const TCHAR * UNDIMediaSettings::GetNDILibRedistUrl() const
```

Возвращает результат TEXT с аргументами NDILIB_REDIST_URL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TEXT(NDILIB_REDIST_URL)
```

<a id="sym-461591"></a>

## UNDIMediaSource::UNDIMediaSource

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 15 · function

```
UNDIMediaSource::UNDIMediaSource()
```

AST с фрагментами · строки 15–40

```
16 Инициализирует — : UCaptureCardMediaSource() , bCaptureAncillary(false) , MaxNumAncillaryFrameBuffer(8) , bCaptureAudio(false) , MaxNumAudioFrameBuffer(8) , bCaptureVideo(true) , MaxNumVideoFrameBuffer(8) , bLogDropFrame(true) , bEncodeTimecodeInTexel(false)
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bOverrideSourceEncoding_DEPRECATED = false;
29   Записывает в OverrideSourceEncoding_DEPRECATED значение EMediaIOCoreSourceEncoding::sRGB
30   Записывает в bOverrideSourceColorSpace_DEPRECATED значение false
31   Записывает в OverrideSourceColorSpace_DEPRECATED значение ETextureColorSpace::TCS_sRGB
32   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
36 Если (!HasAnyFlags(RF_ClassDefaultObject))
38   Вызывает AssignDefaultConfiguration()
```

<a id="sym-461592"></a>

## UNDIMediaSource::GetMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 42 · function

```
bool UNDIMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 42–70

```
44 Если (Key == UE::NDIMediaSourceOptions::SyncTimecodeToSource)
46   Возвращает bSyncTimecodeToSource
48 Если (Key == UE::NDIMediaSourceOptions::CaptureAncillary)
50   Возвращает bCaptureAncillary
52 Если (Key == UE::NDIMediaSourceOptions::CaptureAudio)
54   Возвращает bCaptureAudio
56 Если (Key == UE::NDIMediaSourceOptions::CaptureVideo)
58   Возвращает bCaptureVideo
60 Если (Key == UE::NDIMediaSourceOptions::LogDropFrame)
62   Возвращает bLogDropFrame
64 Если (Key == UE::NDIMediaSourceOptions::EncodeTimecodeInTexel)
66   Возвращает bEncodeTimecodeInTexel
69 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-461593"></a>

## UNDIMediaSource::GetMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 72 · function

```
int64 UNDIMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 72–108

```
74 Если (Key == FMediaIOCoreMediaOption::FrameRateNumerator)
76   Возвращает MediaConfiguration.MediaMode.FrameRate.Numerator
78 Если (Key == FMediaIOCoreMediaOption::FrameRateDenominator)
80   Возвращает MediaConfiguration.MediaMode.FrameRate.Denominator
82 Если (Key == FMediaIOCoreMediaOption::ResolutionWidth)
84   Возвращает MediaConfiguration.MediaMode.Resolution.X
86 Если (Key == FMediaIOCoreMediaOption::ResolutionHeight)
88   Возвращает MediaConfiguration.MediaMode.Resolution.Y
90 Если (Key == UE::NDIMediaSourceOptions::Bandwidth)
92   Возвращает static_cast<int64>(Bandwidth)
94 Если (Key == UE::NDIMediaSourceOptions::MaxAncillaryFrameBuffer)
96   Возвращает MaxNumAncillaryFrameBuffer
98 Если (Key == UE::NDIMediaSourceOptions::MaxAudioFrameBuffer)
100   Возвращает MaxNumAudioFrameBuffer
102 Если (Key == UE::NDIMediaSourceOptions::MaxVideoFrameBuffer)
104   Возвращает MaxNumVideoFrameBuffer
107 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-461594"></a>

## UNDIMediaSource::GetMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 110 · function

```
FString UNDIMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 110–121

```
112 Если (Key == UE::NDIMediaSourceOptions::DeviceName)
114   Возвращает MediaConfiguration.MediaConnection.Device.DeviceName.ToString()
116 Если (Key == FMediaIOCoreMediaOption::VideoModeName)
118   Возвращает MediaConfiguration.MediaMode.GetModeName().ToString()
120 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-461595"></a>

## UNDIMediaSource::HasMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 123 · function

```
bool UNDIMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 123–142

```
125 Возвращает Super::HasMediaOption(Key) || Key == FMediaIOCoreMediaOption::FrameRateNumerator || Key == FMediaIOCoreMediaOption::FrameRateDenominator || Key == FMediaIOCoreMediaOption::ResolutionWidth || Key == FMediaIOCoreMediaOption::ResolutionHeight || Key == FMediaIOCoreMediaOption::VideoModeName || Key == UE::NDIMediaSourceOptions::DeviceName || Key == UE::NDIMediaSourceOptions::Bandwidth || Key == UE::NDIMediaSourceOptions::SyncTimecodeToSource || Key == UE::NDIMediaSourceOptions::LogDropFrame || Key == UE::NDIMediaSourceOptions::EncodeTimecodeInTexel || Key == UE::NDIMediaSourceOptions::CaptureAudio || Key == UE::NDIMediaSourceOptions::CaptureVideo || Key == UE::NDIMediaSourceOptions::CaptureAncillary || Key == UE::NDIMediaSourceOptions::MaxAudioFrameBuffer || Key == UE::NDIMediaSourceOptions::MaxVideoFrameBuffer || Key == UE::NDIMediaSourceOptions::MaxAncillaryFrameBuffer
```

<a id="sym-461596"></a>

## UNDIMediaSource::GetUrl

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 144 · function

```
FString UNDIMediaSource::GetUrl() const
```

AST · строки 144–148

```
147 Возвращает FString::Printf(TEXT("ndi://%s"), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
```

<a id="sym-461597"></a>

## UNDIMediaSource::Validate

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 150 · function

```
bool UNDIMediaSource::Validate() const
```

AST · строки 150–213

```
152 Объявляет — FString FailureReason;
153 Если (bAutoDetectInput)
155   Если (!MediaConfiguration.MediaConnection.IsValid())
157     Вызывает UE_LOGF(LogNDIMedia, Warning, "The MediaConfiguration '%ls' is invalid.", *GetName())
158     Возвращает false
161 Иначе
163   Если (!MediaConfiguration.IsValid())
165     Вызывает UE_LOGF(LogNDIMedia, Warning, "The MediaConfiguration '%ls' is invalid.", *GetName())
166     Возвращает false
170 Если (!bRenderJIT && EvaluationType == EMediaIOSampleEvaluationType::Latest)
172   Вызывает UE_LOGF(LogNDIMedia, Warning, "The MediaSource '%ls' uses 'Latest' evaluation type which requires JIT rendering.", *GetName())
173   Возвращает false
176 Если (bFramelock)
178   Вызывает UE_LOGF(LogNDIMedia, Warning, "The MediaSource '%ls' uses 'Framelock' which has not been implemented yet. This option will be ignored.", *GetName())
181 Объявляет — FNDIMediaModule* NdiModule = FNDIMediaModule::Get();
182 Если (!NdiModule)
184   Вызывает UE_LOGF(LogNDIMedia, Error, "The MediaSource '%ls' failed to validate because the Ndi Module is not loaded.", *GetName())
185   Возвращает false
188 Объявляет — const TSharedPtr<FNDIDeviceProvider> DeviceProvider = NdiModule->GetDeviceProvider();
189 Если (!DeviceProvider)
191   Вызывает UE_LOGF(LogNDIMedia, Error, "The MediaSource '%ls' failed to validate because the Ndi Device Provider is not created.", *GetName())
192   Возвращает false
195 Объявляет — bool bDeviceFound = false;
196 Объявляет — TArray<FMediaIOInputConfiguration> InputConfigurations = DeviceProvider->GetInputConfigurations();
197 Перебор — for (const FMediaIOInputConfiguration& InputConfiguration : InputConfigurations)
199   Если (InputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName == MediaConfiguration.MediaConnection.Device.DeviceName)
201     Записывает в bDeviceFound значение true
202     Выходит из ближайшего цикла или switch — break;
207 Если (!bDeviceFound)
209   Вызывает UE_LOGF(LogNDIMedia, Warning, "The MediaSource '%ls' uses the stream '%ls' that is not currently available.", *GetName(), *MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
212 Возвращает true
```

<a id="sym-461598"></a>

## UNDIMediaSource::PostLoad

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 215 · function

```
void UNDIMediaSource::PostLoad()
```

AST · строки 215–220

```
217 Вызывает Super::PostLoad()
219 Вызывает AssignDefaultConfiguration()
```

<a id="sym-461599"></a>

## UNDIMediaSource::PostEditChangeProperty

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 223 · function

```
void UNDIMediaSource::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 223–227

```
225 Вызывает OnOptionChanged.Broadcast(this, InPropertyChangedEvent)
226 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-461600"></a>

## UNDIMediaSource::AssignDefaultConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaSource.cpp, строка 230 · function

```
void UNDIMediaSource::AssignDefaultConfiguration()
```

AST · строки 230–251

```
232 Если (!MediaConfiguration.IsValid())
234   Если (const FNDIMediaModule* NdiModule = FNDIMediaModule::Get())
236     Если (const TSharedPtr<FNDIDeviceProvider> DeviceProvider = NdiModule->GetDeviceProvider())
238       Объявляет — const TArray<FMediaIOConfiguration> Configurations = DeviceProvider->GetConfigurations();
239       Перебор — for (const FMediaIOConfiguration& Configuration : Configurations)
241         Если (Configuration.bIsInput)
243           Записывает в MediaConfiguration значение Configuration
244           Записывает в bRenderJIT значение false
245           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-461601"></a>

## UNDIMediaTimecodeProvider::FetchTimecode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 9 · function

```
bool UNDIMediaTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

AST · строки 9–22

```
11 Объявляет — FScopeLock Lock(&StateSyncContext);
13 Если (!Receiver || (GetSynchronizationState() != ETimecodeProviderSynchronizationState::Synchronized))
16   Возвращает false
19 Записывает в OutFrameTime значение MostRecentFrameTime
21 Возвращает true
```

<a id="sym-461602"></a>

## UNDIMediaTimecodeProvider::GetSynchronizationState

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 24 · function

```
ETimecodeProviderSynchronizationState UNDIMediaTimecodeProvider::GetSynchronizationState() const
```

AST · строки 24–34

```
26 Объявляет — FScopeLock Lock(&StateSyncContext);
28 Если (!Receiver)
30   Возвращает ETimecodeProviderSynchronizationState::Closed
33 Возвращает State
```

<a id="sym-461603"></a>

## UNDIMediaTimecodeProvider::Initialize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 36 · function

```
bool UNDIMediaTimecodeProvider::Initialize(UEngine * InEngine)
```

AST · строки 36–83

```
38 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
40 Объявляет — FNDISourceSettings SourceSettings;
41 Записывает в SourceSettings.Bandwidth значение Bandwidth
42 Записывает в SourceSettings.bCaptureAudio значение false
43 Записывает в SourceSettings.bCaptureVideo значение true
44 Записывает в SourceSettings.SourceName значение TimecodeConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString()
47 Если (FNDIMediaModule* Module = FNDIMediaModule::Get())
49   Объявляет — FNDIStreamReceiverManager& StreamReceiverManager = Module->GetStreamReceiverManager();
50   Записывает в Receiver значение StreamReceiverManager.FindReceiver(SourceSettings.SourceName)
51   Если (Receiver)
53     Записывает в SourceSettings.bCaptureAudio значение Receiver->GetCurrentSourceSettings().bCaptureAudio
57 Если (!Receiver)
59   Записывает в Receiver значение MakeShared<FNDIStreamReceiver>(FNDIMediaModule::GetNDIRuntimeLibrary())
62 Вызывает Receiver->SetSyncTimecodeToSource(/* bInSyncTimecodeToSource*/true)
63 Вызывает Receiver->Initialize(SourceSettings, FNDIStreamReceiver::ECaptureMode::OnEndFrameRT)
65 Записывает в VideoFrameReceivedHandle значение Receiver->OnVideoFrameReceived.AddLambda([this](FNDIStreamReceiver* InReceiver, const NDIlib_video_frame_v2_t& InVideoFrame, const FTimespan& InTimecode) { FScopeLock Lock(&StateSyncContext); State = ETimecodeProviderSynchronizationState::Synchronized; MostRecentFrameTime = FQualifiedFrameTime(Receiver->GetCurrentTimecode(), Receiver->GetCurrentFrameRate()); })
71 Записывает в ConnectedHandle значение Receiver->OnConnected.AddLambda([this](FNDIStreamReceiver* InReceiver) { FScopeLock Lock(&StateSyncContext); State = ETimecodeProviderSynchronizationState::Synchronizing; })
76 Записывает в DisconnectedHandle значение Receiver->OnDisconnected.AddLambda([this](FNDIStreamReceiver* InReceiver) { FScopeLock Lock(&StateSyncContext); State = ETimecodeProviderSynchronizationState::Closed; })
82 Возвращает true
```

<a id="sym-461604"></a>

## UNDIMediaTimecodeProvider::Initialize::__anon39aaaea40102

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 66 · function

```
UNDIMediaTimecodeProvider::Initialize::__anon39aaaea40102(FNDIStreamReceiver* InReceiver, const NDIlib_video_frame_v2_t& InVideoFrame, const FTimespan& InTimecode)
```

Лямбда AST · строки 66–70

```
65 Захват лямбды — [this]
67 Объявляет — FScopeLock Lock(&StateSyncContext);
68 Записывает в State значение ETimecodeProviderSynchronizationState::Synchronized
69 Записывает в MostRecentFrameTime значение FQualifiedFrameTime(Receiver->GetCurrentTimecode(), Receiver->GetCurrentFrameRate())
```

<a id="sym-461605"></a>

## UNDIMediaTimecodeProvider::Initialize::__anon39aaaea40202

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 72 · function

```
UNDIMediaTimecodeProvider::Initialize::__anon39aaaea40202(FNDIStreamReceiver* InReceiver)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [this]
73 Объявляет — FScopeLock Lock(&StateSyncContext);
74 Записывает в State значение ETimecodeProviderSynchronizationState::Synchronizing
```

<a id="sym-461606"></a>

## UNDIMediaTimecodeProvider::Initialize::__anon39aaaea40302

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 77 · function

```
UNDIMediaTimecodeProvider::Initialize::__anon39aaaea40302(FNDIStreamReceiver* InReceiver)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — [this]
78 Объявляет — FScopeLock Lock(&StateSyncContext);
79 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-461607"></a>

## UNDIMediaTimecodeProvider::Shutdown

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 85 · function

```
void UNDIMediaTimecodeProvider::Shutdown(UEngine * InEngine)
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает ReleaseResources()
```

<a id="sym-461608"></a>

## UNDIMediaTimecodeProvider::BeginDestroy

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 90 · function

```
void UNDIMediaTimecodeProvider::BeginDestroy()
```

AST · строки 90–95

```
92 Вызывает ReleaseResources()
94 Вызывает Super::BeginDestroy()
```

<a id="sym-461609"></a>

## UNDIMediaTimecodeProvider::ReleaseResources

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDIMediaTimecodeProvider.cpp, строка 97 · function

```
void UNDIMediaTimecodeProvider::ReleaseResources()
```

AST · строки 97–110

```
99 Если (Receiver)
101   Вызывает Receiver->OnVideoFrameReceived.Remove(VideoFrameReceivedHandle)
102   Вызывает Receiver->OnConnected.Remove(ConnectedHandle)
103   Вызывает Receiver->OnDisconnected.Remove(DisconnectedHandle)
105 Вызывает VideoFrameReceivedHandle.Reset()
106 Вызывает ConnectedHandle.Reset()
107 Вызывает DisconnectedHandle.Reset()
109 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-461610"></a>

## FNDISourceFinder::FNDISourceFinder

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.cpp, строка 8 · function

```
FNDISourceFinder::FNDISourceFinder(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNdiLib)
```

AST · строки 8–12

```
9 Инициализирует — : NdiLib(InNdiLib)
11 Вызывает Create()
```

<a id="sym-461611"></a>

## FNDISourceFinder::~FNDISourceFinder

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.cpp, строка 14 · function

```
FNDISourceFinder::~FNDISourceFinder()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Destroy()
```

<a id="sym-461612"></a>

## FNDISourceFinder::Validate

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.cpp, строка 20 · function

```
void FNDISourceFinder::Validate(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNdiLib)
```

AST · строки 20–28

```
22 Если (NdiLib->LibHandle != InNdiLib->LibHandle)
24   Вызывает Destroy()
25   Записывает в NdiLib значение InNdiLib
26   Вызывает Create()
```

<a id="sym-461613"></a>

## FNDISourceFinder::GetSources

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.cpp, строка 30 · function

```
TArray<FNDISourceFinder::FNDISourceInfo> FNDISourceFinder::GetSources() const
```

AST · строки 30–48

```
32 Объявляет — FScopeLock Lock(&FindSyncContext);
34 Объявляет — uint32 NumSources = 0;
35 Объявляет — const NDIlib_source_t* Sources = NdiLib->Lib->find_get_current_sources(FindInstance, &NumSources);
37 Объявляет — TArray<FNDISourceInfo> OutSources;
38 Вызывает OutSources.Reserve(NumSources)
39 Цикл — for (uint32 i = 0; i < NumSources; ++i)
41   Объявляет — FNDISourceInfo SourceInfo;
42   Записывает в SourceInfo.Name значение Sources[i].p_ndi_name
43   Записывает в SourceInfo.Url значение Sources[i].p_url_address
44   Вызывает OutSources.Add(SourceInfo)
47 Возвращает OutSources
```

<a id="sym-461614"></a>

## FNDISourceFinder::Create

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.cpp, строка 50 · function

```
void FNDISourceFinder::Create()
```

AST · строки 50–53

```
52 Записывает в FindInstance значение NdiLib->Lib->find_create_v2(nullptr)
```

<a id="sym-461615"></a>

## FNDISourceFinder::Destroy

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.cpp, строка 55 · function

```
void FNDISourceFinder::Destroy()
```

AST · строки 55–62

```
57 Если (FindInstance && NdiLib && NdiLib->IsLoaded())
59   Вызывает NdiLib->Lib->find_destroy(FindInstance)
60   Записывает в FindInstance значение nullptr
```

<a id="sym-461616"></a>

## FNDISourceFinder::FNDISourceFinder

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.h, строка 15 · prototype

```
FNDISourceFinder::FNDISourceFinder(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNdiLib)
```

[Разбор связанной реализации](symbols-0462.md#sym-461610)

<a id="sym-461617"></a>

## FNDISourceFinder::~FNDISourceFinder

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.h, строка 16 · prototype

```
FNDISourceFinder::~FNDISourceFinder()
```

[Разбор связанной реализации](symbols-0462.md#sym-461611)

<a id="sym-461618"></a>

## FNDISourceFinder::Validate

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.h, строка 19 · prototype

```
void FNDISourceFinder::Validate(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNdiLib)
```

[Разбор связанной реализации](symbols-0462.md#sym-461612)

Комментарий исходника

```
Call prior to doing other calls to ensure the runtime lib is up to date.
```

<a id="sym-461619"></a>

## FNDISourceFinder::GetSources

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.h, строка 29 · prototype

```
TArray<FNDISourceInfo> FNDISourceFinder::GetSources() const
```

Комментарий исходника

```
Returns current list of sources discovered on the network.
```

<a id="sym-461620"></a>

## FNDISourceFinder::Create

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.h, строка 32 · prototype

```
void FNDISourceFinder::Create()
```

[Разбор связанной реализации](symbols-0462.md#sym-461614)

<a id="sym-461621"></a>

## FNDISourceFinder::Destroy

Plugins/Media/NDIMedia/Source/NDIMedia/Private/NDISourceFinder.h, строка 33 · prototype

```
void FNDISourceFinder::Destroy()
```

[Разбор связанной реализации](symbols-0462.md#sym-461615)

<a id="sym-461622"></a>

## UE::NDIMediaStreamPlayer::Private::EncodingToString

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaHdrValidation.h, строка 19 · function

```
const TCHAR * UE::NDIMediaStreamPlayer::Private::EncodingToString(UE::Color::EEncoding InEncoding)
```

AST · строки 19–31

```
21 Выбор ветви — switch (InEncoding)
23   Ветка UE::Color::EEncoding::None
23     Возвращает TEXT("None")
24   Ветка UE::Color::EEncoding::Linear
24     Возвращает TEXT("Linear")
25   Ветка UE::Color::EEncoding::sRGB
25     Возвращает TEXT("sRGB")
26   Ветка UE::Color::EEncoding::ST2084
26     Возвращает TEXT("ST2084/PQ")
27   Ветка UE::Color::EEncoding::SLog3
27     Возвращает TEXT("SLog3")
28   Ветка UE::Color::EEncoding::HLG
28     Возвращает TEXT("HLG")
29   Ветка default
29     Возвращает TEXT("Other")
```

<a id="sym-461623"></a>

## UE::NDIMediaStreamPlayer::Private::ColorSpaceToString

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaHdrValidation.h, строка 33 · function

```
FString UE::NDIMediaStreamPlayer::Private::ColorSpaceToString(const UE::Color::FColorSpace & InColorSpace)
```

AST · строки 33–50

```
35 Если (InColorSpace.Equals(UE::Color::FColorSpace::GetRec2020()))
37   Возвращает TEXT("Rec2020")
39 Если (InColorSpace.Equals(UE::Color::FColorSpace::GetSRGB()))
41   Возвращает TEXT("sRGB/Rec709")
44 Объявляет — const FVector2d& R = InColorSpace.GetRedChromaticity();
45 Объявляет — const FVector2d& G = InColorSpace.GetGreenChromaticity();
46 Объявляет — const FVector2d& B = InColorSpace.GetBlueChromaticity();
47 Объявляет — const FVector2d& W = InColorSpace.GetWhiteChromaticity();
48 Возвращает FString::Printf(TEXT("Custom(R=%.4f,%.4f G=%.4f,%.4f B=%.4f,%.4f W=%.4f,%.4f)"), R.X, R.Y, G.X, G.Y, B.X, B.Y, W.X, W.Y)
```

<a id="sym-461624"></a>

## UE::NDIMediaStreamPlayer::Private::FourCCToString

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaHdrValidation.h, строка 52 · function

```
const TCHAR * UE::NDIMediaStreamPlayer::Private::FourCCToString(const int32 InFourCC)
```

AST · строки 52–66

```
54 Выбор ветви — switch (InFourCC)
56   Ветка NDIlib_FourCC_video_type_UYVY
56     Возвращает TEXT("UYVY")
57   Ветка NDIlib_FourCC_video_type_UYVA
57     Возвращает TEXT("UYVA")
58   Ветка NDIlib_FourCC_video_type_BGRA
58     Возвращает TEXT("BGRA")
59   Ветка NDIlib_FourCC_video_type_BGRX
59     Возвращает TEXT("BGRX")
60   Ветка NDIlib_FourCC_video_type_RGBA
60     Возвращает TEXT("RGBA")
61   Ветка NDIlib_FourCC_video_type_RGBX
61     Возвращает TEXT("RGBX")
62   Ветка NDIlib_FourCC_video_type_P216
62     Возвращает TEXT("P216")
63   Ветка NDIlib_FourCC_video_type_PA16
63     Возвращает TEXT("PA16")
64   Ветка default
64     Возвращает TEXT("Unknown")
```

<a id="sym-461625"></a>

## FNDIMediaReceiverPerformanceData::operator ==

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaReceiverPerformanceData.h, строка 41 · function

```
bool FNDIMediaReceiverPerformanceData::operator ==(const FNDIMediaReceiverPerformanceData & other) const
```

AST · строки 41–47

```
43 Возвращает AudioFrames == other.AudioFrames && DroppedAudioFrames == other.DroppedAudioFrames && DroppedMetadataFrames == other.DroppedMetadataFrames && DroppedVideoFrames == other.DroppedVideoFrames && MetadataFrames == other.MetadataFrames && VideoFrames == other.VideoFrames
```

<a id="sym-461626"></a>

## UE::NDIMediaStreamPlayer::Private::FindNodeByTagRecursive

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 67 · function

```
const FXmlNode * UE::NDIMediaStreamPlayer::Private::FindNodeByTagRecursive(const FXmlNode * InNode,const FString & InTag)
```

AST · строки 67–88

```
69 Если (!InNode)
71   Возвращает nullptr
74 Если (InNode->GetTag().Equals(InTag, ESearchCase::IgnoreCase))
76   Возвращает InNode
79 Перебор — for (const FXmlNode* ChildNode : InNode->GetChildrenNodes())
81   Если (const FXmlNode* FoundNode = FindNodeByTagRecursive(ChildNode, InTag))
83     Возвращает FoundNode
87 Возвращает nullptr
```

<a id="sym-461627"></a>

## UE::NDIMediaStreamPlayer::Private::GetAttributeValueCaseInsensitive

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 90 · function

```
FString UE::NDIMediaStreamPlayer::Private::GetAttributeValueCaseInsensitive(const FXmlNode & InNode,const TCHAR * InAttributeName)
```

AST · строки 90–101

```
92 Перебор — for (const FXmlAttribute& Attribute : InNode.GetAttributes())
94   Если (Attribute.GetTag().Equals(InAttributeName, ESearchCase::IgnoreCase))
96     Возвращает Attribute.GetValue()
100 Возвращает FString()
```

<a id="sym-461628"></a>

## UE::NDIMediaStreamPlayer::Private::GetFirstAttributeValueCaseInsensitive

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 104 · function

```
FString UE::NDIMediaStreamPlayer::Private::GetFirstAttributeValueCaseInsensitive(const FXmlNode & InNode,const TStaticArray<const TCHAR *,NumAttributes> & InAttributeNames)
```

AST · строки 104–116

```
106 Перебор — for (const TCHAR* AttributeName : InAttributeNames)
108   Объявляет — const FString Value = GetAttributeValueCaseInsensitive(InNode, AttributeName);
109   Если (!Value.IsEmpty())
111     Возвращает Value
115 Возвращает FString()
```

<a id="sym-461629"></a>

## UE::NDIMediaStreamPlayer::Private::ParseEncodingValue

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 118 · function

```
TOptional<UE::Color::EEncoding> UE::NDIMediaStreamPlayer::Private::ParseEncodingValue(const FString & InValue)
```

AST · строки 118–145

```
120 Объявляет — const FString Value = InValue.ToLower();
122 Если (Value.Contains(TEXT("hlg")))
124   Возвращает UE::Color::EEncoding::HLG
128 Если (Value.Contains(TEXT("2100_pq")) || Value.Contains(TEXT("st2084")) || Value.Contains(TEXT("st_2084")) || Value.Contains(TEXT("smpte2084")))
133   Возвращает UE::Color::EEncoding::ST2084
136 Если (Value.Contains(TEXT("srgb")) || Value.Contains(TEXT("709")) || Value.Contains(TEXT("1886")) || Value.Contains(TEXT("gamma")))
141   Возвращает UE::Color::EEncoding::sRGB
144 Возвращает {}
```

<a id="sym-461630"></a>

## UE::NDIMediaStreamPlayer::Private::ParseColorSpaceValue

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 147 · function

```
TOptional<UE::Color::FColorSpace> UE::NDIMediaStreamPlayer::Private::ParseColorSpaceValue(const FString & InValue)
```

AST · строки 147–162

```
149 Объявляет — const FString Value = InValue.ToLower();
151 Если (Value.Contains(TEXT("2020")) || Value.Contains(TEXT("2100")))
153   Возвращает UE::Color::FColorSpace::GetRec2020()
156 Если (Value.Contains(TEXT("709")) || Value.Contains(TEXT("srgb")))
158   Возвращает UE::Color::FColorSpace::GetSRGB()
161 Возвращает {}
```

<a id="sym-461631"></a>

## UE::NDIMediaStreamPlayer::Private::ParseNdiColorInfo

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 164 · function

```
TOptional<FParsedNdiColorInfo> UE::NDIMediaStreamPlayer::Private::ParseNdiColorInfo(const FString & InMetadata)
```

AST · строки 164–229

```
168 Если (!InMetadata.Contains(TEXT("ndi_color_info"), ESearchCase::IgnoreCase))
170   Возвращает {}
173 Объявляет — FXmlFile XmlFile(InMetadata, EConstructMethod::ConstructFromBuffer);
174 Если (!XmlFile.IsValid())
177   Объявляет — const FString WrappedMetadata = FString::Printf(TEXT("<root>%s</root>"), *InMetadata);
178   Если (!XmlFile.LoadFile(WrappedMetadata, EConstructMethod::ConstructFromBuffer))
180     Возвращает {}
184 Объявляет — const FXmlNode* RootNode = XmlFile.GetRootNode();
185 Объявляет — const FXmlNode* ColorInfoNode = FindNodeByTagRecursive(RootNode, TEXT("ndi_color_info"));
186 Если (!ColorInfoNode)
188   Возвращает {}
191 Объявляет — FParsedNdiColorInfo ParsedInfo;
193 Объявляет — const TStaticArray<const TCHAR*, 4> TransferAttributes = { TEXT("transfer"), TEXT("eotf"), TEXT("transfer_characteristic"), TEXT("transfer_characteristics") };
194 Объявляет — const FString TransferValue = GetFirstAttributeValueCaseInsensitive(*ColorInfoNode, TransferAttributes);
195 Если (!TransferValue.IsEmpty())
197   Записывает в ParsedInfo.Encoding значение ParseEncodingValue(TransferValue)
200 Объявляет — const TStaticArray<const TCHAR*, 7> PrimariesAttributes = { TEXT("primaries"), TEXT("color_primaries"), TEXT("colour_primaries"), TEXT("gamut"), TEXT("colorspace"), TEXT("color_space"), TEXT("colourspace") };
201 Объявляет — const FString PrimariesValue = GetFirstAttributeValueCaseInsensitive(*ColorInfoNode, PrimariesAttributes);
202 Если (!PrimariesValue.IsEmpty())
204   Записывает в ParsedInfo.ColorSpace значение ParseColorSpaceValue(PrimariesValue)
207 Объявляет — FString MatrixValue;
208 Если (!ParsedInfo.ColorSpace.IsSet())
210   Объявляет — const TStaticArray<const TCHAR*, 3> MatrixAttributes = { TEXT("matrix"), TEXT("matrix_coefficients"), TEXT("matrix_coefs") };
211   Записывает в MatrixValue значение GetFirstAttributeValueCaseInsensitive(*ColorInfoNode, MatrixAttributes)
212   Если (!MatrixValue.IsEmpty())
214     Записывает в ParsedInfo.ColorSpace значение ParseColorSpaceValue(MatrixValue)
218 Если (!ParsedInfo.Encoding.IsSet() && !ParsedInfo.ColorSpace.IsSet())
220   Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
221     Вызывает UE_LOGF(LogNDIMedia, VeryVerbose, "[HDR-TEST] ndi_color_info found but no recognized transfer/primaries. transfer='%ls' primaries='%ls' matrix='%ls'", *TransferValue, *PrimariesValue, *MatrixValue)
224   Возвращает {}
228 Возвращает ParsedInfo
```

<a id="sym-461632"></a>

## FNDIMediaStreamPlayer::FNDIMediaStreamPlayer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 232 · function

```
FNDIMediaStreamPlayer::FNDIMediaStreamPlayer(IMediaEventSink & InEventSink)
```

AST · строки 232–240

```
233 Инициализирует — : Super(InEventSink) , NDIPlayerState(EMediaState::Closed) , NdiColorSettings(MakeShared<FNativeMediaSourceColorSettings>()) , EventSink(InEventSink) , TextureSamplePool(new FNDIMediaTextureSamplePool) , AudioSamplePool(new FNDIMediaAudioSamplePool) , MetadataSamplePool(new FNDIMediaBinarySamplePool)
240 Пустое тело функции.
```

<a id="sym-461633"></a>

## FNDIMediaStreamPlayer::~FNDIMediaStreamPlayer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 242 · function

```
FNDIMediaStreamPlayer::~FNDIMediaStreamPlayer()
```

AST · строки 242–248

```
244 Вызывает Close()
246 Вызывает TextureSamplePool.Reset()
247 Вызывает AudioSamplePool.Reset()
```

<a id="sym-461634"></a>

## FNDIMediaStreamPlayer::GetPlayerPluginGUID

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 250 · function

```
FGuid FNDIMediaStreamPlayer::GetPlayerPluginGUID() const
```

AST · строки 250–253

```
252 Возвращает FNDIMediaModule::PlayerPluginGUID
```

<a id="sym-461635"></a>

## FNDIMediaStreamPlayer::OnOptionsChanged

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 256 · function

```
void FNDIMediaStreamPlayer::OnOptionsChanged(UObject * InOptions,FPropertyChangedEvent & InPropertyChanged)
```

AST · строки 256–271

```
258 Если (OptionsObject == InOptions)
260   Если (UMediaSource* InMediaSource = Cast<UMediaSource>(InOptions))
265     Объявляет — TGuardValue ReopenGuard(bIsReopening, true);
266     Вызывает Close()
267     Вызывает Open(InMediaSource->GetUrl(), InMediaSource)
```

<a id="sym-461636"></a>

## FNDIMediaStreamPlayer::Open

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 275 · function

```
bool FNDIMediaStreamPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

AST · строки 275–372

```
277 Если (!Super::Open(InUrl, InOptions))
279   Возвращает false
282 Ветка препроцессора — #if WITH_EDITOR
283   Если (!bIsReopening)
285     Записывает в OptionsObject значение InOptions->ToUObject()
286     Вызывает UNDIMediaSource::OnOptionChanged.RemoveAll(this)
287     Вызывает UNDIMediaSource::OnOptionChanged.AddSP(this, &FNDIMediaStreamPlayer::OnOptionsChanged)
291 Записывает в MaxNumVideoFrameBuffer значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::MaxVideoFrameBuffer, (int64)8)
292 Записывает в MaxNumAudioFrameBuffer значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::MaxAudioFrameBuffer, (int64)8)
293 Записывает в MaxNumMetadataFrameBuffer значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::MaxAncillaryFrameBuffer, (int64)8)
294 Записывает в bEncodeTimecodeInTexel значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::EncodeTimecodeInTexel, false)
297 Вызывает SetupSampleChannels()
300 Записывает в AudioTrackFormat.BitsPerSample значение 32
301 Записывает в AudioTrackFormat.NumChannels значение 0
302 Записывает в AudioTrackFormat.SampleRate значение 44100
303 Записывает в AudioTrackFormat.TypeName значение FString(TEXT("PCM"))
306 Записывает в VideoTrackFormat.Dim значение FIntPoint(0, 0)
308 Записывает в bCaptureVideo значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::CaptureVideo, true)
309 Записывает в bCaptureAudio значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::CaptureAudio, false)
310 Записывает в bCaptureAncillary значение InOptions->GetMediaOption(UE::NDIMediaSourceOptions::CaptureAncillary, false)
311 Записывает в SupportedSampleTypes значение bCaptureVideo ? EMediaIOSampleType::Video : EMediaIOSampleType::None
312 Обновляет SupportedSampleTypes операцией |= с bCaptureAudio ? EMediaIOSampleType::Audio : EMediaIOSampleType::None
313 Обновляет SupportedSampleTypes операцией |= с bCaptureAncillary ? EMediaIOSampleType::Metadata : EMediaIOSampleType::None
314 Вызывает Samples->EnableTimedDataChannels(this, SupportedSampleTypes)
316 Объявляет — FNDISourceSettings SourceSettings;
317 Записывает в SourceSettings.Bandwidth значение static_cast<ENDIReceiverBandwidth>(InOptions->GetMediaOption(UE::NDIMediaSourceOptions::Bandwidth, static_cast<int64>(SourceSettings.Bandwidth)))
318 Записывает в SourceSettings.bCaptureAudio значение bCaptureAudio
319 Записывает в SourceSettings.bCaptureVideo значение bCaptureVideo
321 Объявляет — FString Scheme;
322 Объявляет — FString Location;
323 Если (InUrl.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
325   Записывает в SourceSettings.SourceName значение Location
329 Если (FNDIMediaModule* Module = FNDIMediaModule::Get())
331   Объявляет — FNDIStreamReceiverManager& StreamReceiverManager = Module->GetStreamReceiverManager();
332   Записывает в Receiver значение StreamReceiverManager.FindReceiver(SourceSettings.SourceName)
334   Если (!Receiver)
336     Записывает в Receiver значение MakeShared<FNDIStreamReceiver>(FNDIMediaModule::GetNDIRuntimeLibrary())
340 Если (!Receiver)
342   Вызывает UE_LOGF(LogNDIMedia, Error, "Failed to acquire NDI receiver.")
343   Возвращает false
347 Вызывает ClearNdiColorMetadata()
348 Записывает в VideoReceivedHandle значение Receiver->OnVideoFrameReceived.AddRaw(this, &FNDIMediaStreamPlayer::HandleVideoFrameReceived)
349 Записывает в AudioReceivedHandle значение Receiver->OnAudioFrameReceived.AddRaw(this, &FNDIMediaStreamPlayer::HandleAudioFrameReceived)
350 Записывает в MetadataReceivedHandle значение Receiver->OnMetaDataReceived.AddRaw(this, &FNDIMediaStreamPlayer::HandleMetaDataReceived)
353 Записывает в ConnectedHandle значение Receiver->OnConnected.AddLambda([this](FNDIStreamReceiver* receiver) { NDIPlayerState = EMediaState::Playing; })
357 Записывает в DisconnectedHandle значение Receiver->OnDisconnected.AddLambda([this](FNDIStreamReceiver* receiver) { ClearNdiColorMetadata(); NDIPlayerState = EMediaState::Closed; })
364 Записывает в CurrentState значение EMediaState::Preparing
365 Записывает в NDIPlayerState значение EMediaState::Preparing
366 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
368 Вызывает Receiver->SetSyncTimecodeToSource(InOptions->GetMediaOption(UE::NDIMediaSourceOptions::SyncTimecodeToSource, true))
371 Возвращает Receiver->Initialize(SourceSettings, FNDIStreamReceiver::ECaptureMode::Manual)
```

<a id="sym-461637"></a>

## FNDIMediaStreamPlayer::Open::__anonc6b555440102

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 354 · function

```
FNDIMediaStreamPlayer::Open::__anonc6b555440102(FNDIStreamReceiver* receiver)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [this]
355 Записывает в NDIPlayerState значение EMediaState::Playing
```

<a id="sym-461638"></a>

## FNDIMediaStreamPlayer::Open::__anonc6b555440202

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 358 · function

```
FNDIMediaStreamPlayer::Open::__anonc6b555440202(FNDIStreamReceiver* receiver)
```

Лямбда AST · строки 358–361

```
357 Захват лямбды — [this]
359 Вызывает ClearNdiColorMetadata()
360 Записывает в NDIPlayerState значение EMediaState::Closed
```

<a id="sym-461639"></a>

## FNDIMediaStreamPlayer::Close

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 374 · function

```
void FNDIMediaStreamPlayer::Close()
```

AST · строки 374–413

```
376 Записывает в NDIPlayerState значение EMediaState::Closed
378 Ветка препроцессора — #if WITH_EDITOR
379   Записывает в bHasRecordedSourceOpenedEvent значение false
382 Если (Receiver != nullptr)
385   Вызывает Receiver->OnVideoFrameReceived.Remove(VideoReceivedHandle)
386   Вызывает VideoReceivedHandle.Reset()
387   Вызывает Receiver->OnAudioFrameReceived.Remove(AudioReceivedHandle)
388   Вызывает AudioReceivedHandle.Reset()
389   Вызывает Receiver->OnMetaDataReceived.Remove(MetadataReceivedHandle)
390   Вызывает MetadataReceivedHandle.Reset()
391   Вызывает Receiver->OnConnected.Remove(ConnectedHandle)
392   Вызывает ConnectedHandle.Reset()
393   Вызывает Receiver->OnDisconnected.Remove(DisconnectedHandle)
394   Вызывает DisconnectedHandle.Reset()
396   Вызывает Receiver.Reset()
399 Вызывает TextureSamplePool->Reset()
400 Вызывает AudioSamplePool->Reset()
401 Вызывает MetadataSamplePool->Reset()
402 Вызывает ClearNdiColorMetadata()
404 Ветка препроцессора — #if WITH_EDITOR
405   Если (!bIsReopening)
407     Записывает в OptionsObject значение nullptr
408     Вызывает UNDIMediaSource::OnOptionChanged.RemoveAll(this)
412 Вызывает Super::Close()
```

<a id="sym-461640"></a>

## FNDIMediaStreamPlayer::GetStats

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 415 · function

```
FString FNDIMediaStreamPlayer::GetStats() const
```

AST · строки 415–434

```
417 Объявляет — FString Stats;
419 Если (Receiver)
421   Объявляет — const FNDIMediaReceiverPerformanceData PerformanceData = Receiver->GetPerformanceData();
422   Обновляет Stats операцией += с FString::Printf(TEXT("Video Frames: %lld"), PerformanceData.VideoFrames)
423   Обновляет Stats операцией += с FString::Printf(TEXT("Dropped Video Frames: %lld"), PerformanceData.DroppedVideoFrames)
424   Обновляет Stats операцией += с FString::Printf(TEXT("Audio Frames: %lld"), PerformanceData.AudioFrames)
425   Обновляет Stats операцией += с FString::Printf(TEXT("Dropped Audio Frames: %lld"), PerformanceData.DroppedAudioFrames)
426   Обновляет Stats операцией += с FString::Printf(TEXT("Metadata Frames: %lld"), PerformanceData.MetadataFrames)
427   Обновляет Stats операцией += с FString::Printf(TEXT("Dropped Metadata Frames: %lld"), PerformanceData.DroppedMetadataFrames)
429 Иначе
431   Записывает в Stats значение FString(TEXT("Receiver not available."))
433 Возвращает Stats
```

<a id="sym-461641"></a>

## FNDIMediaStreamPlayer::TickInput

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 436 · function

```
void FNDIMediaStreamPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTime)
```

AST · строки 436–463

```
439 Объявляет — EMediaState NewState = NDIPlayerState;
441 Если (NewState != CurrentState)
443   Записывает в CurrentState значение NewState
444   Если (CurrentState == EMediaState::Playing)
446     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
447     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
448     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
450   Иначе
450     Если (NewState == EMediaState::Error)
452       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
453       Вызывает Close()
457 Если (CurrentState != EMediaState::Playing)
459   Завершает вызов без значения
462 Вызывает TickTimeManagement()
```

<a id="sym-461642"></a>

## FNDIMediaStreamPlayer::HasVideoSamplesWithCustomConverter

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 465 · function

```
bool FNDIMediaStreamPlayer::HasVideoSamplesWithCustomConverter() const
```

AST · строки 465–476

```
467 Объявляет — const TArray<TSharedPtr<IMediaTextureSample>> TextureSamples = Samples->GetVideoSamples();
469 Если (!TextureSamples.IsEmpty() && TextureSamples[0])
473   Возвращает static_cast<const FNDIMediaTextureSample*>(TextureSamples[0].Get())->CustomConverter != nullptr
475 Возвращает false
```

<a id="sym-461643"></a>

## FNDIMediaStreamPlayer::TickFetch

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 478 · function

```
void FNDIMediaStreamPlayer::TickFetch(FTimespan InDeltaTime,FTimespan InTime)
```

AST · строки 478–541

```
480 Вызывает Super::TickFetch(InDeltaTime, InTime)
482 Если (CurrentState == EMediaState::Preparing || CurrentState == EMediaState::Playing)
484   Если (Receiver != nullptr)
486     Если (bCaptureAudio)
488       Вызывает Receiver->FetchAudio(InTime)
490     Если (bCaptureVideo)
492       Вызывает Receiver->FetchVideo(InTime)
494     Если (bCaptureAncillary)
497       Цикл с условием — while (Receiver->FetchMetadata(InTime))
502 Если (CurrentState == EMediaState::Playing)
505   Записывает в AudioTrackFormat.NumChannels значение NDIThreadAudioChannels
506   Записывает в AudioTrackFormat.SampleRate значение NDIThreadAudioSampleRate
508   Если (Receiver)
510     Записывает в VideoFrameRate значение Receiver->GetCurrentFrameRate()
511     Записывает в VideoTrackFormat.FrameRates значение TRange<float>(VideoFrameRate.AsDecimal())
512     Записывает в VideoTrackFormat.FrameRate значение VideoFrameRate.AsDecimal()
516     Если (VideoTrackFormat.Dim != Receiver->GetCurrentResolution())
518       Записывает в VideoTrackFormat.Dim значение Receiver->GetCurrentResolution()
519       Вызывает NotifyVideoFormatDetected()
521       Ветка препроцессора — #if WITH_EDITOR
523         Если (!bHasRecordedSourceOpenedEvent && VideoTrackFormat.Dim != FIntPoint::ZeroValue)
525           Вызывает RecordSourceOpenedEvent()
526           Записывает в bHasRecordedSourceOpenedEvent значение true
532     Если (BaseSettings.FrameRate != VideoFrameRate)
534       Записывает в BaseSettings.FrameRate значение VideoFrameRate
535       Вызывает SetupSampleChannels()
539   Вызывает VerifyFrameDropCount()
```

<a id="sym-461644"></a>

## FNDIMediaStreamPlayer::HandleVideoFrameReceived

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 543 · function

```
void FNDIMediaStreamPlayer::HandleVideoFrameReceived(FNDIStreamReceiver * InReceiver,const NDIlib_video_frame_v2_t & InVideoFrame,const FTimespan & InTime)
```

AST · строки 543–623

```
545 Если (!InReceiver)
547   Завершает вызов без значения
550 Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
551   Объявляет — const int64 FrameIndex = UE::NDIMediaStreamPlayer::Private::GHdrValidationFrameCounter.Increment();
552   Вызывает UE_LOGF(LogNDIMedia, VeryVerbose, "[HDR-TEST] VideoFrame#%lld FourCC=%ls (0x%08x) Dim=%dx%d Stride=%d MetadataAttached=%ls", FrameIndex, UE::NDIMediaStreamPlayer::Private::FourCCToString(InVideoFrame.FourCC), static_cast<uint32>(InVideoFrame.FourCC), InVideoFrame.xres, InVideoFrame.yres, InVideoFrame.line_stride_in_bytes, InVideoFrame.p_metadata != nullptr ? TEXT("Yes") : TEXT("No"))
563 Если (InVideoFrame.p_metadata != nullptr)
565   Вызывает ApplyNdiColorMetadata(UTF8_TO_TCHAR(InVideoFrame.p_metadata))
568 Вызывает UpdateNdiColorSettings()
570 Объявляет — TSharedRef<FNDIMediaTextureSample> TextureSample = TextureSamplePool->AcquireShared();
572 Объявляет — FTimecode SourceTimecode = InReceiver->GetCurrentTimecode();
574 Объявляет — FTimespan SampleTime = InTime;
576 Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode)
578   Записывает в SampleTime значение SourceTimecode.ToTimespan(InReceiver->GetCurrentFrameRate())
581 Если (TextureSample->Initialize(InVideoFrame, NdiColorSettings, SampleTime, SourceTimecode))
583   Если (TextureSample->CustomConverter)
585     Вызывает TextureSample->CustomConverter->Setup(TextureSample)
588   Вызывает TextureSample->SetColorConversionSettings(OCIOSettings)
590   Если (bEncodeTimecodeInTexel && InVideoFrame.frame_format_type == NDIlib_frame_format_type_progressive)
592     Объявляет — EMediaIOCoreEncodePixelFormat EncodePixelFormat;
593     Объявляет — bool bEncodeSupported = true;
595     Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_UYVY || InVideoFrame.FourCC == NDIlib_FourCC_video_type_UYVA)
600       Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::CharUYVY
602     Иначе
602       Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_BGRA || InVideoFrame.FourCC == NDIlib_FourCC_video_type_RGBA || InVideoFrame.FourCC == NDIlib_FourCC_video_type_BGRX)
606         Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::CharBGRA
608       Иначе
610         Записывает в EncodePixelFormat значение EMediaIOCoreEncodePixelFormat::CharUYVY
611         Записывает в bEncodeSupported значение false
614     Если (bEncodeSupported)
616       Объявляет — FMediaIOCoreEncodeTime EncodeTime(EncodePixelFormat, const_cast<void*>(TextureSample->GetBuffer()), InVideoFrame.line_stride_in_bytes, InVideoFrame.xres, InVideoFrame.yres);
617       Вызывает EncodeTime.Render(SourceTimecode.Hours, SourceTimecode.Minutes, SourceTimecode.Seconds, SourceTimecode.Frames)
621   Вызывает AddVideoSample(TextureSample)
```

<a id="sym-461645"></a>

## FNDIMediaStreamPlayer::HandleAudioFrameReceived

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 625 · function

```
void FNDIMediaStreamPlayer::HandleAudioFrameReceived(FNDIStreamReceiver * InReceiver,const NDIlib_audio_frame_v2_t & InAudioFrame,const FTimespan & InTime)
```

AST · строки 625–669

```
627 Объявляет — FNDIMediaRuntimeLibrary* NdiLib = Receiver->GetNdiLib();
628 Если (!NdiLib || !NdiLib->IsLoaded())
630   Завершает вызов без значения
633 Объявляет — TSharedRef<FNDIMediaAudioSample> AudioSample = AudioSamplePool->AcquireShared();
639 Объявляет — const int32 available_samples = InAudioFrame.no_samples * InAudioFrame.no_channels;
640 Объявляет — void* SampleBuffer = AudioSample->RequestBuffer(available_samples);
642 Если (SampleBuffer != nullptr)
645   Объявляет — NDIlib_audio_frame_interleaved_32s_t audio_frame_32s( InAudioFrame.sample_rate, InAudioFrame.no_channels, InAudioFrame.no_samples, InAudioFrame.timecode, 20, static_cast<int32_t*>(SampleBuffer));
654   Вызывает NdiLib->Lib->util_audio_to_interleaved_32s_v2(&InAudioFrame, &audio_frame_32s)
657   Если (AudioSample->SetProperties(available_samples , audio_frame_32s.no_channels , audio_frame_32s.sample_rate , InTime , TOptional<FTimecode>()))
663     Записывает в NDIThreadAudioChannels значение audio_frame_32s.no_channels
664     Записывает в NDIThreadAudioSampleRate значение audio_frame_32s.sample_rate
666     Вызывает AddAudioSample(AudioSample)
```

<a id="sym-461646"></a>

## FNDIMediaStreamPlayer::HandleMetaDataReceived

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 671 · function

```
void FNDIMediaStreamPlayer::HandleMetaDataReceived(FNDIStreamReceiver * InReceiver,FString InData,bool bInAttachedToVideoFrame)
```

AST · строки 671–679

```
673 Если (InReceiver == nullptr || bInAttachedToVideoFrame)
675   Завершает вызов без значения
678 Вызывает ApplyNdiColorMetadata(InData)
```

<a id="sym-461647"></a>

## FNDIMediaStreamPlayer::ApplyNdiColorMetadata

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 681 · function

```
void FNDIMediaStreamPlayer::ApplyNdiColorMetadata(const FString & InData)
```

AST · строки 681–729

```
683 Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
684   Вызывает UE_LOGF(LogNDIMedia, VeryVerbose, "[HDR-TEST] Metadata packet received (Chars=%d, Has ndi_color_info=%ls)", InData.Len(), InData.Contains(TEXT("ndi_color_info"), ESearchCase::IgnoreCase) ? TEXT("Yes") : TEXT("No"))
693 Объявляет — FScopeLock Lock(&MetadataColorSyncContext);
694 Если (LastAppliedMetadata.Equals(InData, ESearchCase::CaseSensitive))
696   Завершает вызов без значения
698 Записывает в LastAppliedMetadata значение InData
701 Объявляет — const TOptional<UE::NDIMediaStreamPlayer::Private::FParsedNdiColorInfo> ParsedColorInfo = UE::NDIMediaStreamPlayer::Private::ParseNdiColorInfo(InData);
702 Если (!ParsedColorInfo.IsSet())
704   Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
705     Если (InData.Contains(TEXT("ndi_color_info"), ESearchCase::IgnoreCase))
707       Вызывает UE_LOGF(LogNDIMedia, Warning, "[HDR-TEST] Failed to parse ndi_color_info metadata. First 256 chars: %ls", *InData.Left(256))
710   Завершает вызов без значения
713 Объявляет — FScopeLock Lock(&MetadataColorSyncContext);
714 Если (ParsedColorInfo->Encoding.IsSet())
716   Записывает в StreamEncodingOverride значение ParsedColorInfo->Encoding.GetValue()
719 Если (ParsedColorInfo->ColorSpace.IsSet())
721   Записывает в StreamColorSpaceOverride значение ParsedColorInfo->ColorSpace
724 Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
725   Вызывает UE_LOGF(LogNDIMedia, VeryVerbose, "[HDR-TEST] Stream overrides updated from metadata: Encoding=%ls ColorSpace=%ls", StreamEncodingOverride != UE::Color::EEncoding::None ? UE::NDIMediaStreamPlayer::Private::EncodingToString(StreamEncodingOverride) : TEXT("Unset"), StreamColorSpaceOverride.IsSet() ? *UE::NDIMediaStreamPlayer::Private::ColorSpaceToString(StreamColorSpaceOverride.GetValue()) : TEXT("Unset"))
```

<a id="sym-461648"></a>

## FNDIMediaStreamPlayer::ClearNdiColorMetadata

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 731 · function

```
void FNDIMediaStreamPlayer::ClearNdiColorMetadata()
```

AST · строки 731–741

```
733 Объявляет — FScopeLock Lock(&MetadataColorSyncContext);
734 Записывает в StreamEncodingOverride значение UE::Color::EEncoding::None
735 Вызывает StreamColorSpaceOverride.Reset()
736 Вызывает LastAppliedMetadata.Reset()
738 Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
739   Вызывает UE_LOGF(LogNDIMedia, VeryVerbose, "[HDR-TEST] Cleared stream color metadata overrides.")
```

<a id="sym-461649"></a>

## FNDIMediaStreamPlayer::VerifyFrameDropCount

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 743 · function

```
void FNDIMediaStreamPlayer::VerifyFrameDropCount()
```

AST · строки 743–746

```
744 Пустое тело функции.
```

<a id="sym-461650"></a>

## FNDIMediaStreamPlayer::UpdateNdiColorSettings

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 748 · function

```
void FNDIMediaStreamPlayer::UpdateNdiColorSettings()
```

AST · строки 748–817

```
750 Если (!NdiColorSettings)
752   Записывает в NdiColorSettings значение MakeShared<FNativeMediaSourceColorSettings>()
756 Вызывает NdiColorSettings->SetEncodingOverride(UE::Color::EEncoding::sRGB)
757 Вызывает NdiColorSettings->SetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB())
758 Вызывает NdiColorSettings->SetReferenceWhiteOverride(UE::Color::EReferenceWhite::None)
760 Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
761   Объявляет — const UE::Color::EEncoding PreSourceEncoding = NdiColorSettings->GetEncodingOverride();
762   Объявляет — const UE::Color::FColorSpace PreSourceColorSpace = NdiColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB());
767 Объявляет — FScopeLock Lock(&MetadataColorSyncContext);
769 Если (StreamEncodingOverride != UE::Color::EEncoding::None)
771   Вызывает NdiColorSettings->SetEncodingOverride(StreamEncodingOverride)
774 Если (StreamColorSpaceOverride.IsSet())
776   Вызывает NdiColorSettings->SetColorSpaceOverride(StreamColorSpaceOverride.GetValue())
781 Если (SourceColorSettings)
783   Если (SourceColorSettings->HasEncodingOverride())
785     Вызывает NdiColorSettings->SetEncodingOverride(SourceColorSettings->GetEncodingOverride())
787     Вызывает NdiColorSettings->SetReferenceWhiteOverride(SourceColorSettings->GetReferenceWhiteOverride())
789   Если (SourceColorSettings->HasColorSpaceOverride())
791     Вызывает NdiColorSettings->SetColorSpaceOverride(SourceColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB()))
795 Ветка препроцессора — #if NDI_MEDIA_HDR_VALIDATION_TEST
796   Объявляет — const bool bSourceHasEncodingOverride = SourceColorSettings ? SourceColorSettings->HasEncodingOverride() : false;
797   Объявляет — const bool bSourceHasColorSpaceOverride = SourceColorSettings ? SourceColorSettings->HasColorSpaceOverride() : false;
798   Объявляет — const UE::Color::EEncoding SourceEncoding = (bSourceHasEncodingOverride && SourceColorSettings) ? SourceColorSettings->GetEncodingOverride() : UE::Color::EEncoding::None;
802   Объявляет — const UE::Color::FColorSpace SourceColorSpace = (bSourceHasColorSpaceOverride && SourceColorSettings) ? SourceColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB()) : UE::Color::FColorSpace::GetSRGB();
807   Вызывает UE_LOGF(LogNDIMedia, VeryVerbose, "[HDR-TEST] PreSource NdiColorSettings: Encoding=%ls ColorSpace=%ls | MediaSource Overrides: HasEncoding=%ls(%ls) HasColorSpace=%ls(%ls)", UE::NDIMediaStreamPlayer::Private::EncodingToString(PreSourceEncoding), *UE::NDIMediaStreamPlayer::Private::ColorSpaceToString(PreSourceColorSpace), bSourceHasEncodingOverride ? TEXT("Yes") : TEXT("No"), bSourceHasEncodingOverride ? UE::NDIMediaStreamPlayer::Private::EncodingToString(SourceEncoding) : TEXT("N/A"), bSourceHasColorSpaceOverride ? TEXT("Yes") : TEXT("No"), bSourceHasColorSpaceOverride ? *UE::NDIMediaStreamPlayer::Private::ColorSpaceToString(SourceColorSpace) : TEXT("N/A"))
```

<a id="sym-461651"></a>

## FNDIMediaStreamPlayer::IsHardwareReady

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 819 · function

```
bool FNDIMediaStreamPlayer::IsHardwareReady() const
```

Результат определяет оператор == для левого операнда NDIPlayerState и правого операнда EMediaState::Playing.

AST · строки 819–822

```
821 Возвращает NDIPlayerState == EMediaState::Playing
```

<a id="sym-461652"></a>

## FNDIMediaStreamPlayer::SetupSampleChannels

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 824 · function

```
void FNDIMediaStreamPlayer::SetupSampleChannels()
```

AST · строки 824–837

```
826 Объявляет — FMediaIOSamplingSettings VideoSettings = BaseSettings;
827 Записывает в VideoSettings.BufferSize значение MaxNumVideoFrameBuffer
828 Вызывает Samples->InitializeVideoBuffer(VideoSettings)
830 Объявляет — FMediaIOSamplingSettings AudioSettings = BaseSettings;
831 Записывает в AudioSettings.BufferSize значение MaxNumAudioFrameBuffer
832 Вызывает Samples->InitializeAudioBuffer(AudioSettings)
834 Объявляет — FMediaIOSamplingSettings MetadataSettings = BaseSettings;
835 Записывает в MetadataSettings.BufferSize значение MaxNumMetadataFrameBuffer
836 Вызывает Samples->InitializeMetadataBuffer(MetadataSettings)
```

<a id="sym-461653"></a>

## FNDIMediaStreamPlayer::GetNumVideoFrameBuffers

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 839 · function

```
uint32 FNDIMediaStreamPlayer::GetNumVideoFrameBuffers() const
```

AST · строки 839–842

```
841 Возвращает MaxNumVideoFrameBuffer
```

<a id="sym-461654"></a>

## FNDIMediaStreamPlayer::AcquireTextureSample_AnyThread

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 844 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FNDIMediaStreamPlayer::AcquireTextureSample_AnyThread() const
```

Возвращает результат TextureSamplePool->AcquireShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–848

```
847 Возвращает TextureSamplePool->AcquireShared()
```

<a id="sym-461655"></a>

## FNDIMediaTextureSampleConverterWrapper::Convert

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 861 · function

```
bool FNDIMediaTextureSampleConverterWrapper::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 861–893

```
864 Если (!FMediaIOCoreTextureSampleConverter::Convert(RHICmdList, InDstTexture, Hints))
866   Возвращает false
869 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleBase> ProxySample = JITRProxySample.Pin();
870 Если (!ProxySample.IsValid())
872   Возвращает false
876 Объявляет — const FNDIMediaTextureSample* ProxySampleNdi = static_cast<FNDIMediaTextureSample*>(ProxySample.Get());
878 Если (ProxySampleNdi->bIsCustomFormat)
880   Если (IMediaTextureSampleConverter* CustomConverter = ProxySampleNdi->CustomConverter.Get())
883     Если (InDstTexture.IsValid())
885       Возвращает CustomConverter->Convert(RHICmdList, InDstTexture, Hints)
888   Возвращает false
892 Возвращает true
```

<a id="sym-461656"></a>

## FNDIMediaTextureSampleConverterWrapper::GetConverterInfoFlags

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 895 · function

```
uint32 FNDIMediaTextureSampleConverterWrapper::GetConverterInfoFlags() const
```

AST · строки 895–912

```
899 Если (TSharedPtr<FMediaIOCoreTextureSampleBase> ProxySample = JITRProxySample.Pin())
901   Если (TSharedPtr<FMediaIOCorePlayerBase> Player = ProxySample->GetPlayer())
903     Если (static_cast<FNDIMediaStreamPlayer*>(Player.Get())->HasVideoSamplesWithCustomConverter())
906       Возвращает ConverterInfoFlags_Default
911 Возвращает FMediaIOCoreTextureSampleConverter::GetConverterInfoFlags()
```

<a id="sym-461657"></a>

## FNDIMediaStreamPlayer::CreateTextureSampleConverter

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 916 · function

```
TSharedPtr<FMediaIOCoreTextureSampleConverter> FNDIMediaStreamPlayer::CreateTextureSampleConverter() const
```

AST · строки 916–919

```
918 Возвращает MakeShared<FNDIMediaTextureSampleConverterWrapper>()
```

<a id="sym-461658"></a>

## FNDIMediaStreamPlayer::GetAnalyticsEventAttributes

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 922 · function

```
void FNDIMediaStreamPlayer::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 922–949

```
924 Если (!Receiver.IsValid())
926   Завершает вызов без значения
929 Объявляет — const FIntPoint& Resolution = Receiver->GetCurrentResolution();
930 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionWidth"), FString::Printf(TEXT("%d"), Resolution.X)))
931 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionHeight"), FString::Printf(TEXT("%d"), Resolution.Y)))
932 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("FrameRate"), Receiver->GetCurrentFrameRate().ToPrettyText().ToString()))
934 Если (StreamColorSpaceOverride.IsSet())
936   Объявляет — const UE::Color::FColorSpace& ColorSpace = StreamColorSpaceOverride.GetValue();
937   Объявляет — FVector2d Red, Green, Blue, White;
938   Вызывает ColorSpace.GetChromaticities(Red, Green, Blue, White)
939   Объявляет — const FString ColorSpaceStr = FString::Format(TEXT("R:{0} G:{1} B:{2} W:{3}"), { Red.ToString(), Green.ToString(), Blue.ToString(), White.ToString() });
940   Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ColorSpaceOverride"), ColorSpaceStr))
943 Если (StreamEncodingOverride != UE::Color::EEncoding::None)
945   Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("Encoding"), UEnum::GetValueAsString((ETextureSourceEncoding)StreamEncodingOverride)))
948 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("UsesOCIO"), OCIOSettings.IsValid() && OCIOSettings->IsValid() ? TEXT("Yes") : TEXT("No")))
```

<a id="sym-461659"></a>

## FNDIMediaStreamPlayer::GetDisplayIcon

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.cpp, строка 954 · function

```
const FSlateBrush * FNDIMediaStreamPlayer::GetDisplayIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 954–957

```
956 Возвращает nullptr
```

<a id="sym-461660"></a>

## FNDIMediaStreamPlayer::FNDIMediaStreamPlayer

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 24 · prototype

```
FNDIMediaStreamPlayer::FNDIMediaStreamPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0462.md#sym-461632)

<a id="sym-461661"></a>

## FNDIMediaStreamPlayer::GetPlayerPluginGUID

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 29 · prototype

```
FGuid FNDIMediaStreamPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461634)

Комментарий исходника

```
~ Begin IMediaPlayer
```

<a id="sym-461662"></a>

## FNDIMediaStreamPlayer::Open

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 30 · prototype

```
bool FNDIMediaStreamPlayer::Open(const FString & InUrl,const IMediaOptions * InOptions)
```

[Разбор связанной реализации](symbols-0462.md#sym-461636)

<a id="sym-461663"></a>

## FNDIMediaStreamPlayer::Close

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 31 · prototype

```
void FNDIMediaStreamPlayer::Close()
```

[Разбор связанной реализации](symbols-0462.md#sym-461639)

<a id="sym-461664"></a>

## FNDIMediaStreamPlayer::GetStats

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 32 · prototype

```
FString FNDIMediaStreamPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461640)

<a id="sym-461665"></a>

## FNDIMediaStreamPlayer::TickInput

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 33 · prototype

```
void FNDIMediaStreamPlayer::TickInput(FTimespan InDeltaTime,FTimespan InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461641)

<a id="sym-461666"></a>

## FNDIMediaStreamPlayer::TickFetch

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 34 · prototype

```
void FNDIMediaStreamPlayer::TickFetch(FTimespan InDeltaTime,FTimespan InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461643)

<a id="sym-461667"></a>

## FNDIMediaStreamPlayer::HasVideoSamplesWithCustomConverter

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 40 · prototype

```
bool FNDIMediaStreamPlayer::HasVideoSamplesWithCustomConverter() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461642)

Комментарий исходника

```
Inspects the pending NDI video samples to determine if they have a custom converter.
```

<a id="sym-461668"></a>

## FNDIMediaStreamPlayer::IsHardwareReady

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 44 · prototype

```
bool FNDIMediaStreamPlayer::IsHardwareReady() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461651)

Комментарий исходника

```
~ Begin FMediaIOCorePlayerBase
```

<a id="sym-461669"></a>

## FNDIMediaStreamPlayer::SetupSampleChannels

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 45 · prototype

```
void FNDIMediaStreamPlayer::SetupSampleChannels()
```

[Разбор связанной реализации](symbols-0462.md#sym-461652)

<a id="sym-461670"></a>

## FNDIMediaStreamPlayer::GetNumVideoFrameBuffers

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 46 · prototype

```
uint32 FNDIMediaStreamPlayer::GetNumVideoFrameBuffers() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461653)

<a id="sym-461671"></a>

## FNDIMediaStreamPlayer::AcquireTextureSample_AnyThread

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 47 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FNDIMediaStreamPlayer::AcquireTextureSample_AnyThread() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461654)

<a id="sym-461672"></a>

## FNDIMediaStreamPlayer::CreateTextureSampleConverter

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 48 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleConverter> FNDIMediaStreamPlayer::CreateTextureSampleConverter() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461657)

<a id="sym-461673"></a>

## FNDIMediaStreamPlayer::GetAnalyticsEventPrefix

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 51 · function

```
FString FNDIMediaStreamPlayer::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.NDI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает TEXT("MediaFramework.NDI")
```

<a id="sym-461674"></a>

## FNDIMediaStreamPlayer::GetAnalyticsEventAttributes

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 52 · prototype

```
void FNDIMediaStreamPlayer::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461658)

<a id="sym-461675"></a>

## FNDIMediaStreamPlayer::ShouldAutoRecordSourceOpenedEvent

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 53 · function

```
bool FNDIMediaStreamPlayer::ShouldAutoRecordSourceOpenedEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-461676"></a>

## FNDIMediaStreamPlayer::GetDisplayIcon

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 60 · prototype

```
const FSlateBrush * FNDIMediaStreamPlayer::GetDisplayIcon() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461659)

<a id="sym-461677"></a>

## FNDIMediaStreamPlayer::OnOptionsChanged

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 66 · prototype

```
void FNDIMediaStreamPlayer::OnOptionsChanged(UObject * InOptions,FPropertyChangedEvent & InPropertyChanged)
```

[Разбор связанной реализации](symbols-0462.md#sym-461635)

<a id="sym-461678"></a>

## FNDIMediaStreamPlayer::HandleVideoFrameReceived

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 70 · prototype

```
void FNDIMediaStreamPlayer::HandleVideoFrameReceived(FNDIStreamReceiver * InReceiver,const NDIlib_video_frame_v2_t & InVideoFrame,const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461644)

Комментарий исходника

```
Callback handler for video frame reception.
```

<a id="sym-461679"></a>

## FNDIMediaStreamPlayer::HandleAudioFrameReceived

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 73 · prototype

```
void FNDIMediaStreamPlayer::HandleAudioFrameReceived(FNDIStreamReceiver * InReceiver,const NDIlib_audio_frame_v2_t & InAudioFrame,const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461645)

Комментарий исходника

```
Callback handler for audio frame reception.
```

<a id="sym-461680"></a>

## FNDIMediaStreamPlayer::HandleMetaDataReceived

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 76 · prototype

```
void FNDIMediaStreamPlayer::HandleMetaDataReceived(FNDIStreamReceiver * InReceiver,FString InData,bool bInAttachedToVideoFrame)
```

[Разбор связанной реализации](symbols-0462.md#sym-461646)

Комментарий исходника

```
Callback handler for metadata reception.
```

<a id="sym-461681"></a>

## FNDIMediaStreamPlayer::VerifyFrameDropCount

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 78 · prototype

```
void FNDIMediaStreamPlayer::VerifyFrameDropCount()
```

[Разбор связанной реализации](symbols-0462.md#sym-461649)

<a id="sym-461682"></a>

## FNDIMediaStreamPlayer::UpdateNdiColorSettings

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 81 · prototype

```
void FNDIMediaStreamPlayer::UpdateNdiColorSettings()
```

[Разбор связанной реализации](symbols-0462.md#sym-461650)

Комментарий исходника

```
Update the color settings resulting from Ndi setting + media source overrides.
```

<a id="sym-461683"></a>

## FNDIMediaStreamPlayer::ApplyNdiColorMetadata

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 84 · prototype

```
void FNDIMediaStreamPlayer::ApplyNdiColorMetadata(const FString & InData)
```

[Разбор связанной реализации](symbols-0462.md#sym-461647)

Комментарий исходника

```
Parse and apply stream color metadata received from NDI.
```

<a id="sym-461684"></a>

## FNDIMediaStreamPlayer::ClearNdiColorMetadata

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaStreamPlayer.h, строка 87 · prototype

```
void FNDIMediaStreamPlayer::ClearNdiColorMetadata()
```

[Разбор связанной реализации](symbols-0462.md#sym-461648)

Комментарий исходника

```
Clear stream-derived color metadata.
```

<a id="sym-461685"></a>

## UE::NDIMediaTextureSample::Private::MakeYuvToRgbNarrow16BitMatrix

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 22 · function

```
FMatrix UE::NDIMediaTextureSample::Private::MakeYuvToRgbNarrow16BitMatrix(const FMatrix & InUnscaled)
```

AST · строки 22–32

```
24 Объявляет — FMatrix Scaled = InUnscaled;
25 Цикл — for (int32 Row = 0; Row < 3; ++Row)
27   Обновляет Scaled.M[Row][0] операцией *= с LumaScaleNarrow16Bit
28   Обновляет Scaled.M[Row][1] операцией *= с ChromaScaleNarrow16Bit
29   Обновляет Scaled.M[Row][2] операцией *= с ChromaScaleNarrow16Bit
31 Возвращает Scaled
```

<a id="sym-461686"></a>

## UE::NDIMediaTextureSample::Private::GetYuvToRgbNarrow16Bit

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 37 · function

```
const FMatrix & UE::NDIMediaTextureSample::Private::GetYuvToRgbNarrow16Bit(bool bRec2020)
```

Границы Ctags · строки 37–42

```
39 Объявляет — static const FMatrix Rec709Matrix = MakeYuvToRgbNarrow16BitMatrix(MediaShaders::YuvToRgbRec709Unscaled);
40 Объявляет — static const FMatrix Rec2020Matrix = MakeYuvToRgbNarrow16BitMatrix(MediaShaders::YuvToRgbRec2020Unscaled);
41 Возвращает bRec2020 ? Rec2020Matrix : Rec709Matrix
```

<a id="sym-461687"></a>

## UE::NDIMediaTextureSample::Private::BuildSampleToRGB

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 46 · function

```
FMatrix44f UE::NDIMediaTextureSample::Private::BuildSampleToRGB(const FMatrix & YuvToRgb,const FVector & YuvOffset)
```

AST · строки 46–53

```
48 Объявляет — FMatrix Pre = FMatrix::Identity;
49 Записывает в Pre.M[0][3] значение -YuvOffset.X
50 Записывает в Pre.M[1][3] значение -YuvOffset.Y
51 Записывает в Pre.M[2][3] значение -YuvOffset.Z
52 Возвращает FMatrix44f(YuvToRgb * Pre)
```

<a id="sym-461688"></a>

## FNDIMediaTextureSample::Initialize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 56 · function

```
bool FNDIMediaTextureSample::Initialize(const NDIlib_video_frame_v2_t & InVideoFrame,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings,const FTimespan & InTime,const TOptional<FTimecode> & InTimecode)
```

AST · строки 56–182

```
58 Записывает в bIsCustomFormat значение false
59 Записывает в CustomConversionMode значение ECustomConversionMode::None
60 Записывает в bIsProgressive значение true
61 Записывает в FieldIndex значение 0
63 Объявляет — uint32 FrameBufferSize = 0;
64 Объявляет — uint32 FrameStride = InVideoFrame.line_stride_in_bytes;
65 Объявляет — EMediaTextureSampleFormat FrameSampleFormat;
66 Объявляет — bool bNeedConverter = false;
67 Объявляет — ECustomConversionMode DesiredConversionMode = ECustomConversionMode::None;
68 Объявляет — const void* FrameBuffer = InVideoFrame.p_data;
70 Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_UYVY)
72   Записывает в FrameBufferSize значение InVideoFrame.line_stride_in_bytes * InVideoFrame.yres
73   Записывает в FrameSampleFormat значение EMediaTextureSampleFormat::CharUYVY
75 Иначе
75   Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_BGRA)
77     Записывает в FrameBufferSize значение InVideoFrame.line_stride_in_bytes * InVideoFrame.yres
78     Записывает в FrameSampleFormat значение EMediaTextureSampleFormat::CharBGRA
80   Иначе
80     Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_RGBA || InVideoFrame.FourCC == NDIlib_FourCC_video_type_RGBX)
83       Записывает в FrameBufferSize значение InVideoFrame.line_stride_in_bytes * InVideoFrame.yres
84       Записывает в FrameSampleFormat значение EMediaTextureSampleFormat::CharRGBA
86     Иначе
86       Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_UYVA)
89         Записывает в bNeedConverter значение true
90         Записывает в DesiredConversionMode значение ECustomConversionMode::UYVA8
91         Записывает в FrameBufferSize значение InVideoFrame.line_stride_in_bytes * InVideoFrame.yres + InVideoFrame.xres*InVideoFrame.yres
92         Записывает в FrameSampleFormat значение EMediaTextureSampleFormat::CharRGBA
94       Иначе
94         Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_P216)
96           Если (InVideoFrame.line_stride_in_bytes < InVideoFrame.xres * static_cast<int32>(sizeof(uint16)))
98             Возвращает false
105           Записывает в bNeedConverter значение true
106           Записывает в DesiredConversionMode значение ECustomConversionMode::P216
107           Записывает в FrameBufferSize значение InVideoFrame.line_stride_in_bytes * InVideoFrame.yres * 2
108           Записывает в FrameSampleFormat значение EMediaTextureSampleFormat::FloatRGBA
110         Иначе
110           Если (InVideoFrame.FourCC == NDIlib_FourCC_video_type_PA16)
112             Если (InVideoFrame.line_stride_in_bytes < InVideoFrame.xres * static_cast<int32>(sizeof(uint16)))
114               Возвращает false
118             Записывает в bNeedConverter значение true
119             Записывает в DesiredConversionMode значение ECustomConversionMode::PA16
120             Записывает в FrameBufferSize значение InVideoFrame.line_stride_in_bytes * InVideoFrame.yres * 3
121             Записывает в FrameSampleFormat значение EMediaTextureSampleFormat::FloatRGBA
123           Иначе
125             Возвращает false
129 Объявляет — TSharedPtr<FNDIMediaTextureSampleConverter> ConverterBackup = CustomConverter;
131 Объявляет — bool bInitSuccess = false;
133 Выбор ветви — switch (InVideoFrame.frame_format_type)
135   Ветка NDIlib_frame_format_type_progressive
136     Записывает в bInitSuccess значение Super::Initialize(FrameBuffer , FrameBufferSize , FrameStride , InVideoFrame.xres , InVideoFrame.yres , FrameSampleFormat , InTime , FFrameRate(InVideoFrame.frame_rate_N, InVideoFrame.frame_rate_D) , InTimecode , InSourceColorSettings)
146     Записывает в bIsProgressive значение true
147     Выходит из ближайшего цикла или switch — break;
149   Ветка NDIlib_frame_format_type_field_0
150   Ветка NDIlib_frame_format_type_field_1
151     Записывает в bInitSuccess значение Super::InitializeWithEvenOddLine(InVideoFrame.frame_format_type == NDIlib_frame_format_type_field_0 , FrameBuffer , FrameBufferSize , FrameStride , InVideoFrame.xres , InVideoFrame.yres , FrameSampleFormat , InTime , FFrameRate(InVideoFrame.frame_rate_N, InVideoFrame.frame_rate_D) , InTimecode , InSourceColorSettings)
162     Записывает в bIsProgressive значение false
163     Записывает в FieldIndex значение InVideoFrame.frame_format_type == NDIlib_frame_format_type_field_0 ? 0 : 1
164     Выходит из ближайшего цикла или switch — break;
165   Ветка default
166     Выходит из ближайшего цикла или switch — break;
169 Если (bInitSuccess && bNeedConverter)
171   Записывает в bIsCustomFormat значение bNeedConverter
175   Записывает в CustomConversionMode значение DesiredConversionMode
178   Записывает в CustomConverter значение ConverterBackup.IsValid() ? ConverterBackup : MakeShared<FNDIMediaTextureSampleConverter>()
181 Возвращает bInitSuccess
```

<a id="sym-461689"></a>

## FNDIMediaTextureSample::GetSampleToRGBMatrix

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 184 · function

```
FMatrix44f FNDIMediaTextureSample::GetSampleToRGBMatrix() const
```

AST · строки 184–218

```
186 Если (CustomConversionMode == ECustomConversionMode::None)
188   Возвращает Super::GetSampleToRGBMatrix()
196 Если (CustomConversionMode == ECustomConversionMode::P216 || CustomConversionMode == ECustomConversionMode::PA16)
198   Объявляет — const bool bRec2020 = GetSourceColorSpace().Equals(UE::Color::FColorSpace::GetRec2020());
199   Возвращает UE::NDIMediaTextureSample::Private::BuildSampleToRGB( UE::NDIMediaTextureSample::Private::GetYuvToRgbNarrow16Bit(bRec2020), MediaShaders::YUVOffset16bits)
208 Объявляет — const UE::Color::EEncoding CurrentEncoding = GetEncodingType();
209 Если (CurrentEncoding == UE::Color::EEncoding::sRGB || CurrentEncoding == UE::Color::EEncoding::Linear)
211   Возвращает Super::GetSampleToRGBMatrix()
214 Объявляет — const bool bRec2020 = GetSourceColorSpace().Equals(UE::Color::FColorSpace::GetRec2020());
215 Возвращает UE::NDIMediaTextureSample::Private::BuildSampleToRGB( bRec2020 ? MediaShaders::YuvToRgbRec2020Scaled : MediaShaders::YuvToRgbRec709Scaled, MediaShaders::YUVOffset8bits)
```

<a id="sym-461690"></a>

## FNDIMediaTextureSample::GetMediaTextureSampleConverter

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 220 · function

```
IMediaTextureSampleConverter * FNDIMediaTextureSample::GetMediaTextureSampleConverter()
```

AST · строки 220–227

```
222 Если (bIsCustomFormat)
224   Возвращает CustomConverter.Get()
226 Возвращает Super::GetMediaTextureSampleConverter()
```

<a id="sym-461691"></a>

## FNDIMediaTextureSample::CopyConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 229 · function

```
void FNDIMediaTextureSample::CopyConfiguration(const TSharedPtr<FMediaIOCoreTextureSampleBase> & SourceSample)
```

AST · строки 229–248

```
231 Если (FNDIMediaTextureSample* SourceSampleNdi = static_cast<FNDIMediaTextureSample*>(SourceSample.Get()))
233   Записывает в bIsCustomFormat значение SourceSampleNdi->bIsCustomFormat
234   Записывает в CustomConversionMode значение SourceSampleNdi->CustomConversionMode
235   Записывает в bIsProgressive значение SourceSampleNdi->bIsProgressive
236   Записывает в FieldIndex значение SourceSampleNdi->FieldIndex
237   Записывает в CustomConverter значение SourceSampleNdi->CustomConverter
241 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleConverter> ProxyConverterBackup = Converter;
244 Вызывает FMediaIOCoreTextureSampleBase::CopyConfiguration(SourceSample)
247 Записывает в Converter значение ProxyConverterBackup
```

<a id="sym-461692"></a>

## FNDIMediaTextureSample::FreeSample

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.cpp, строка 250 · function

```
void FNDIMediaTextureSample::FreeSample()
```

AST · строки 250–259

```
255 Записывает в bIsCustomFormat значение false
256 Записывает в CustomConversionMode значение ECustomConversionMode::None
257 Вызывает CustomConverter.Reset()
258 Вызывает FMediaIOCoreTextureSampleBase::FreeSample()
```

<a id="sym-461693"></a>

## FNDIMediaTextureSample::GetSampleToRGBMatrix

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.h, строка 42 · prototype

```
FMatrix44f FNDIMediaTextureSample::GetSampleToRGBMatrix() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461689)

Комментарий исходника

```
~ Begin IMediaTextureSample
```

<a id="sym-461694"></a>

## FNDIMediaTextureSample::GetMediaTextureSampleConverter

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.h, строка 44 · prototype

```
IMediaTextureSampleConverter * FNDIMediaTextureSample::GetMediaTextureSampleConverter()
```

[Разбор связанной реализации](symbols-0462.md#sym-461690)

<a id="sym-461695"></a>

## FNDIMediaTextureSample::CopyConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.h, строка 49 · prototype

```
void FNDIMediaTextureSample::CopyConfiguration(const TSharedPtr<FMediaIOCoreTextureSampleBase> & SourceSample)
```

[Разбор связанной реализации](symbols-0462.md#sym-461691)

Комментарий исходника

```
~ Begin FMediaIOCoreTextureSampleBase
```

<a id="sym-461696"></a>

## FNDIMediaTextureSample::FreeSample

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.h, строка 50 · prototype

```
void FNDIMediaTextureSample::FreeSample()
```

[Разбор связанной реализации](symbols-0462.md#sym-461692)

<a id="sym-461697"></a>

## FNDIMediaTextureSample::Initialize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSample.h, строка 61 · prototype

```
bool FNDIMediaTextureSample::Initialize(const NDIlib_video_frame_v2_t & InVideoFrame,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings,const FTimespan & InTime,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0462.md#sym-461688)

Комментарий исходника

```
Initialize the sample.

@param InVideoFrame Received Video frame data from NDI.
@param InSourceColorSettings Information about the texture color encoding and color space.
@param InTime Current playback time of the sample.
@return true if the sample was correctly initialized, false otherwise.
```

<a id="sym-461698"></a>

## UE::NDIMediaTextureSampleConverter::GetColorSpaceConversionMatrixForSample

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.cpp, строка 13 · function

```
FMatrix44f UE::NDIMediaTextureSampleConverter::GetColorSpaceConversionMatrixForSample(const TSharedPtr<FNDIMediaTextureSample> & InSample)
```

AST · строки 13–35

```
15 Объявляет — FMatrix44f OutColorSpaceMatrix;
17 Объявляет — const UE::Color::FColorSpace& Working = UE::Color::FColorSpace::GetWorking();
19 Если (InSample->GetMediaTextureSampleColorConverter())
21   Записывает в OutColorSpaceMatrix значение FMatrix44f::Identity
23 Иначе
25   Записывает в OutColorSpaceMatrix значение UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(InSample->GetSourceColorSpace(), Working, InSample->GetChromaticAdapationMethod()))
28 Объявляет — const float NormalizationFactor = InSample->GetHDRNitsNormalizationFactor();
29 Если (NormalizationFactor != 1.0f)
31   Записывает в OutColorSpaceMatrix значение OutColorSpaceMatrix.ApplyScale(NormalizationFactor)
34 Возвращает OutColorSpaceMatrix
```

<a id="sym-461699"></a>

## FNDIMediaTextureSampleConverter::Setup

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.cpp, строка 38 · function

```
void FNDIMediaTextureSampleConverter::Setup(const TSharedPtr<FNDIMediaTextureSample> & InSample)
```

Выполняет присваивание SampleWeak из InSample. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в SampleWeak значение InSample
```

<a id="sym-461700"></a>

## FNDIMediaTextureSampleConverter::GetConverterInfoFlags

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.cpp, строка 43 · function

```
uint32 FNDIMediaTextureSampleConverter::GetConverterInfoFlags() const
```

AST · строки 43–46

```
45 Возвращает ConverterInfoFlags_Default
```

<a id="sym-461701"></a>

## FNDIMediaTextureSampleConverter::Convert

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.cpp, строка 49 · function

```
bool FNDIMediaTextureSampleConverter::Convert(FRHICommandListImmediate & InRHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & InHints)
```

AST с фрагментами · строки 49–168

```
51 Объявляет — TSharedPtr<FNDIMediaTextureSample> Sample = SampleWeak.Pin();
52 Если (!Sample || !Sample->GetBuffer())
54   Возвращает false
57 Если (!UpdateInputTextures(InRHICmdList, Sample))
59   Возвращает false
63 Объявляет — FIntPoint FieldSize = Sample->GetDim();
64 Объявляет — FIntPoint FrameSize = Sample->bIsProgressive ? FieldSize : FIntPoint(FieldSize.X, FieldSize.Y*2);
68 Объявляет — const float FieldUVOffset = Sample->FieldIndex ? 0.5f/FrameSize.Y : 0.f;
69 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(InRHICmdList, 0.f, 1.f, 0.f-FieldUVOffset, 1.f-FieldUVOffset);
71 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
73 Вызывает InRHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
74 Операция — ON_SCOPE_EXIT {InRHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::RTV, ERHIAccess::SRVGraphics));}
76 Объявляет — FRHIRenderPassInfo RPInfo(InDstTexture.GetReference(), ERenderTargetActions::DontLoad_Store);
78 Вызывает InRHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia(NDI)"))
79 Операция — ON_SCOPE_EXIT { InRHICmdList.EndRenderPass(); }
81 Вызывает InRHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
83 Объявляет — FIntPoint OutputSize(InDstTexture->GetSizeXYZ().X, InDstTexture->GetSizeXYZ().Y);
84 Вызывает InRHICmdList.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f)
86 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
87 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
88 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
89 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
92 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
93 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
94 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
95 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
97 Если (Sample->CustomConversionMode == FNDIMediaTextureSample::ECustomConversionMode::UYVA8)
99   Объявляет — TShaderMapRef<FNDIMediaShaderUYVAtoBGRAPS> ConvertShader(ShaderMap);
100   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
103   Вызывает SetGraphicsPipelineState(InRHICmdList, GraphicsPSOInit, 0)
105   Объявляет — FNDIMediaShaderUYVAtoBGRAPS::FParameters Params( SourceYUVTexture, SourceAlphaTexture, OutputSize, Sample->GetSampleToRGBMatrix(), Sample->GetEncodingType(), UE::NDIMediaTextureSampleConverter::GetColorSpaceConversionMatrixForSample(Sample), Sample->GetToneMapMethod());
114   Вызывает SetShaderParametersLegacyPS(InRHICmdList, ConvertShader, Params)
116 Иначе
116   Если (Sample->CustomConversionMode == FNDIMediaTextureSample::ECustomConversionMode::P216)
118     Объявляет — TShaderMapRef<FNDIMediaShaderP216toBGRAPS> ConvertShader(ShaderMap);
119     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
122     Вызывает SetGraphicsPipelineState(InRHICmdList, GraphicsPSOInit, 0)
124     Объявляет — FNDIMediaShaderP216toBGRAPS::FParameters Params( SourceYTexture, SourceUVTexture, OutputSize, Sample->GetSampleToRGBMatrix(), Sample->GetEncodingType(), UE::NDIMediaTextureSampleConverter::GetColorSpaceConversionMatrixForSample(Sample), Sample->GetToneMapMethod());
133     Вызывает SetShaderParametersLegacyPS(InRHICmdList, ConvertShader, Params)
135   Иначе
135     Если (Sample->CustomConversionMode == FNDIMediaTextureSample::ECustomConversionMode::PA16)
137       Объявляет — TShaderMapRef<FNDIMediaShaderPA16toBGRAPS> ConvertShader(ShaderMap);
138       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
141       Вызывает SetGraphicsPipelineState(InRHICmdList, GraphicsPSOInit, 0)
143       Объявляет — FNDIMediaShaderPA16toBGRAPS::FParameters Params( SourceYTexture, SourceUVTexture, SourceA16Texture, OutputSize, Sample->GetSampleToRGBMatrix(), Sample->GetEncodingType(), UE::NDIMediaTextureSampleConverter::GetColorSpaceConversionMatrixForSample(Sample), Sample->GetToneMapMethod());
153       Вызывает SetShaderParametersLegacyPS(InRHICmdList, ConvertShader, Params)
155     Иначе
157       Возвращает false
160 Вызывает InRHICmdList.SetStreamSource(0, VertexBuffer, 0)
163 Вызывает InRHICmdList.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f)
165 Вызывает InRHICmdList.DrawPrimitive(0, 2, 1)
167 Возвращает true
```

<a id="sym-461702"></a>

## FNDIMediaTextureSampleConverter::UpdateInputTextures

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.cpp, строка 170 · function

```
bool FNDIMediaTextureSampleConverter::UpdateInputTextures(FRHICommandList & InRHICmdList,const TSharedPtr<FNDIMediaTextureSample> & InSample)
```

AST · строки 170–301

```
172 Объявляет — const uint8* Buffer = static_cast<const uint8*>(InSample->GetBuffer());
174 Если (!Buffer)
176   Возвращает false
179 Объявляет — FIntPoint FieldSize = InSample->GetDim();
180 Объявляет — FIntPoint FrameSize = InSample->bIsProgressive ? FieldSize : FIntPoint(FieldSize.X, FieldSize.Y*2);
181 Объявляет — const FNDIMediaTextureSample::ECustomConversionMode ConversionMode = InSample->CustomConversionMode;
182 Если (ConversionMode == FNDIMediaTextureSample::ECustomConversionMode::None)
184   Возвращает false
187 Объявляет — const bool bModeChanged = PreviousConversionMode != static_cast<uint8>(ConversionMode);
191 Если (bModeChanged)
193   Если (ConversionMode != FNDIMediaTextureSample::ECustomConversionMode::UYVA8)
195     Вызывает SourceYUVTexture.SafeRelease()
196     Вызывает SourceAlphaTexture.SafeRelease()
198   Если (ConversionMode != FNDIMediaTextureSample::ECustomConversionMode::P216 && ConversionMode != FNDIMediaTextureSample::ECustomConversionMode::PA16)
201     Вызывает SourceYTexture.SafeRelease()
202     Вызывает SourceUVTexture.SafeRelease()
203     Вызывает SourceA16Texture.SafeRelease()
205   Иначе
205     Если (ConversionMode == FNDIMediaTextureSample::ECustomConversionMode::P216)
207       Вызывает SourceA16Texture.SafeRelease()
211 Если (ConversionMode == FNDIMediaTextureSample::ECustomConversionMode::UYVA8)
213   Если (!SourceYUVTexture.IsValid() || !SourceAlphaTexture.IsValid() || FrameSize != PreviousFrameSize || bModeChanged)
215     Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("NDIMediaReceiverInterlacedAlphaSourceTexture")) .SetExtent(FieldSize.X / 2, FieldSize.Y) .SetFormat(PF_B8G8R8A8) .SetNumMips(1) .SetFlags(ETextureCreateFlags::RenderTargetable);
220     Записывает в SourceYUVTexture значение InRHICmdList.CreateTexture(CreateDesc)
222     Объявляет — const FRHITextureCreateDesc CreateAlphaDesc = FRHITextureCreateDesc::Create2D(TEXT("NDIMediaReceiverInterlacedAlphaSourceAlphaTexture")) .SetExtent(FieldSize.X, FieldSize.Y) .SetFormat(PF_A8) .SetNumMips(1) .SetFlags(ETextureCreateFlags::RenderTargetable);
227     Записывает в SourceAlphaTexture значение InRHICmdList.CreateTexture(CreateAlphaDesc)
230   Объявляет — FUpdateTextureRegion2D YUVRegion(0, 0, 0, 0, FieldSize.X/2, FieldSize.Y);
231   Вызывает InRHICmdList.UpdateTexture2D(SourceYUVTexture, 0, YUVRegion, InSample->GetStride(), const_cast<uint8*>(Buffer))
232   Вызывает InRHICmdList.Transition(FRHITransitionInfo(SourceYUVTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
234   Объявляет — FUpdateTextureRegion2D AlphaRegion(0, 0, 0, 0, FieldSize.X, FieldSize.Y);
235   Вызывает InRHICmdList.UpdateTexture2D(SourceAlphaTexture, 0, AlphaRegion, FrameSize.X, const_cast<uint8*>(Buffer + (FieldSize.Y * InSample->GetStride())))
236   Вызывает InRHICmdList.Transition(FRHITransitionInfo(SourceAlphaTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
238 Иначе
238   Если (ConversionMode == FNDIMediaTextureSample::ECustomConversionMode::P216 || ConversionMode == FNDIMediaTextureSample::ECustomConversionMode::PA16)
241     Объявляет — const bool bHasAlphaPlane = (ConversionMode == FNDIMediaTextureSample::ECustomConversionMode::PA16);
242     Объявляет — const uint32 PairWidth = static_cast<uint32>((FieldSize.X + 1) / 2);
243     Объявляет — const uint32 LumaStride = InSample->GetStride();
244     Если (LumaStride < static_cast<uint32>(FieldSize.X * static_cast<int32>(sizeof(uint16))))
246       Возвращает false
249     Если (!SourceYTexture.IsValid() || !SourceUVTexture.IsValid() || (bHasAlphaPlane && !SourceA16Texture.IsValid()) || FrameSize != PreviousFrameSize || bModeChanged)
251       Объявляет — const FRHITextureCreateDesc CreateYDesc = FRHITextureCreateDesc::Create2D(TEXT("NDIMediaReceiverP216SourceYTexture")) .SetExtent(FieldSize.X, FieldSize.Y) .SetFormat(PF_G16) .SetNumMips(1) .SetFlags(ETextureCreateFlags::ShaderResource);
256       Записывает в SourceYTexture значение InRHICmdList.CreateTexture(CreateYDesc)
258       Объявляет — const FRHITextureCreateDesc CreateUVDesc = FRHITextureCreateDesc::Create2D(TEXT("NDIMediaReceiverP216SourceUVTexture")) .SetExtent(PairWidth, FieldSize.Y) .SetFormat(PF_G16R16) .SetNumMips(1) .SetFlags(ETextureCreateFlags::ShaderResource);
263       Записывает в SourceUVTexture значение InRHICmdList.CreateTexture(CreateUVDesc)
265       Если (bHasAlphaPlane)
267         Объявляет — const FRHITextureCreateDesc CreateADesc = FRHITextureCreateDesc::Create2D(TEXT("NDIMediaReceiverPA16SourceATexture")) .SetExtent(FieldSize.X, FieldSize.Y) .SetFormat(PF_G16) .SetNumMips(1) .SetFlags(ETextureCreateFlags::ShaderResource);
272         Записывает в SourceA16Texture значение InRHICmdList.CreateTexture(CreateADesc)
276     Объявляет — FUpdateTextureRegion2D YRegion(0, 0, 0, 0, FieldSize.X, FieldSize.Y);
277     Вызывает InRHICmdList.UpdateTexture2D(SourceYTexture, 0, YRegion, LumaStride, const_cast<uint8*>(Buffer))
278     Вызывает InRHICmdList.Transition(FRHITransitionInfo(SourceYTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
280     Объявляет — const uint8* UVPlane = Buffer + (FieldSize.Y * LumaStride);
281     Объявляет — FUpdateTextureRegion2D UVRegion(0, 0, 0, 0, PairWidth, FieldSize.Y);
282     Вызывает InRHICmdList.UpdateTexture2D(SourceUVTexture, 0, UVRegion, LumaStride, const_cast<uint8*>(UVPlane))
283     Вызывает InRHICmdList.Transition(FRHITransitionInfo(SourceUVTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
285     Если (bHasAlphaPlane)
287       Объявляет — const uint8* APlane = UVPlane + (FieldSize.Y * LumaStride);
288       Объявляет — FUpdateTextureRegion2D ARegion(0, 0, 0, 0, FieldSize.X, FieldSize.Y);
289       Вызывает InRHICmdList.UpdateTexture2D(SourceA16Texture, 0, ARegion, LumaStride, const_cast<uint8*>(APlane))
290       Вызывает InRHICmdList.Transition(FRHITransitionInfo(SourceA16Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
293   Иначе
295     Возвращает false
298 Записывает в PreviousConversionMode значение static_cast<uint8>(ConversionMode)
299 Записывает в PreviousFrameSize значение FrameSize
300 Возвращает true
```

<a id="sym-461703"></a>

## FNDIMediaTextureSampleConverter::Setup

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.h, строка 13 · prototype

```
void FNDIMediaTextureSampleConverter::Setup(const TSharedPtr<FNDIMediaTextureSample> & InSample)
```

[Разбор связанной реализации](symbols-0462.md#sym-461699)

Комментарий исходника

```
Configures settings to convert incoming sample
```

<a id="sym-461704"></a>

## FNDIMediaTextureSampleConverter::GetConverterInfoFlags

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.h, строка 16 · prototype

```
uint32 FNDIMediaTextureSampleConverter::GetConverterInfoFlags() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461700)

Комментарий исходника

```
~ Begin IMediaTextureSampleConverter
```

<a id="sym-461705"></a>

## FNDIMediaTextureSampleConverter::Convert

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.h, строка 17 · prototype

```
bool FNDIMediaTextureSampleConverter::Convert(FRHICommandListImmediate & InRHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & InHints)
```

[Разбор связанной реализации](symbols-0462.md#sym-461701)

<a id="sym-461706"></a>

## FNDIMediaTextureSampleConverter::UpdateInputTextures

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIMediaTextureSampleConverter.h, строка 22 · prototype

```
bool FNDIMediaTextureSampleConverter::UpdateInputTextures(FRHICommandList & InRHICmdList,const TSharedPtr<FNDIMediaTextureSample> & InSample)
```

[Разбор связанной реализации](symbols-0462.md#sym-461702)

Комментарий исходника

```
Prepare the input textures from the sample buffer.
```

<a id="sym-461707"></a>

## FNDISourceSettings::IsValid

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDISourceSettings.h, строка 35 · function

```
bool FNDISourceSettings::IsValid() const
```

AST · строки 35–38

```
37 Возвращает !SourceName.IsEmpty()
```

<a id="sym-461708"></a>

## FNDISourceSettings::operator ==

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDISourceSettings.h, строка 40 · function

```
bool FNDISourceSettings::operator ==(const FNDISourceSettings & InOther) const
```

AST · строки 40–44

```
42 Возвращает this->Bandwidth == InOther.Bandwidth && this->SourceName == InOther.SourceName && this->bCaptureVideo == InOther.bCaptureVideo && this->bCaptureAudio == InOther.bCaptureAudio
```

<a id="sym-461709"></a>

## UE::NDIStreamReceiver::Private::GetNDIBandwidth

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 34 · function

```
NDIlib_recv_bandwidth_e UE::NDIStreamReceiver::Private::GetNDIBandwidth(ENDIReceiverBandwidth InBandwidth)
```

AST · строки 34–49

```
36 Выбор ветви — switch (InBandwidth)
38   Ветка ENDIReceiverBandwidth::Highest
39     Возвращает NDIlib_recv_bandwidth_highest
40   Ветка ENDIReceiverBandwidth::MetadataOnly
41     Возвращает NDIlib_recv_bandwidth_metadata_only
42   Ветка ENDIReceiverBandwidth::AudioOnly
43     Возвращает NDIlib_recv_bandwidth_audio_only
44   Ветка ENDIReceiverBandwidth::Lowest
45     Возвращает NDIlib_recv_bandwidth_lowest
46   Ветка default
47     Возвращает NDIlib_recv_bandwidth_highest
```

<a id="sym-461710"></a>

## UE::NDIStreamReceiver::Private::GetNDIRecvColorFormat

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 51 · function

```
NDIlib_recv_color_format_e UE::NDIStreamReceiver::Private::GetNDIRecvColorFormat()
```

AST · строки 51–61

```
53 Выбор ветви — switch (CVarNDIReceiverColorFormat.GetValueOnAnyThread())
55   Ветка 1
56     Возвращает NDIlib_recv_color_format_fastest
57   Ветка 0
58   Ветка default
59     Возвращает NDIlib_recv_color_format_best
```

<a id="sym-461711"></a>

## UE::NDIStreamReceiver::Private::ToTimecode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 63 · function

```
FTimecode UE::NDIStreamReceiver::Private::ToTimecode(const FTimespan & InTime,const FFrameRate & InFrameRate)
```

AST · строки 63–68

```
65 Объявляет — const bool bDropFrame = FTimecode::IsDropFormatTimecodeSupported(InFrameRate);
66 Объявляет — constexpr bool bRollOver = true;
67 Возвращает FTimecode::FromTimespan(InTime, InFrameRate, bDropFrame, bRollOver)
```

<a id="sym-461712"></a>

## UE::NDIStreamReceiver::Private::ToTimecode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 70 · function

```
FTimecode UE::NDIStreamReceiver::Private::ToTimecode(int64 InSourceTicks,const FFrameRate & InFrameRate)
```

AST · строки 70–74

```
72 Объявляет — FTimespan Time = FTimespan::FromSeconds(InSourceTicks / (double)1e+7);
73 Возвращает ToTimecode(Time, InFrameRate)
```

<a id="sym-461713"></a>

## FNDIStreamReceiver::FNDIStreamReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 77 · function

```
FNDIStreamReceiver::FNDIStreamReceiver(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNdiLib)
```

AST · строки 77–82

```
78 Инициализирует — : Resolution(0, 0) , bUseFrameSync(CVarNDIUseFrameSync.GetValueOnAnyThread()) , NdiLib(InNdiLib)
81 Пустое тело функции.
```

<a id="sym-461714"></a>

## FNDIStreamReceiver::~FNDIStreamReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 84 · function

```
FNDIStreamReceiver::~FNDIStreamReceiver()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Shutdown()
```

<a id="sym-461715"></a>

## FNDIStreamReceiver::Initialize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 89 · function

```
bool FNDIStreamReceiver::Initialize(const FNDISourceSettings & InSourceSettings,ECaptureMode InCaptureMode)
```

AST · строки 89–149

```
91 Если (!ReceiveInstance)
94   Объявляет — NDIlib_recv_create_v3_t ReceiveSettings;
95   Записывает в ReceiveSettings.allow_video_fields значение false
96   Записывает в ReceiveSettings.bandwidth значение NDIlib_recv_bandwidth_highest
97   Записывает в ReceiveSettings.color_format значение UE::NDIStreamReceiver::Private::GetNDIRecvColorFormat()
99   Записывает в ReceiveInstance значение NdiLib->Lib->recv_create_v3(&ReceiveSettings)
101   Если (!ReceiveInstance)
103     Вызывает UE_LOGF(LogNDIMedia, Error, "Failed to create NDI receiver.")
104     Возвращает false
109 Если (InSourceSettings.IsValid())
112   Вызывает ChangeConnection(InSourceSettings)
115 Если (InCaptureMode == ECaptureMode::OnEndFrameRT)
119   Вызывает FCoreDelegates::OnEndFrameRT.Remove(FrameEndRTHandle)
120   Вызывает FrameEndRTHandle.Reset()
121   Записывает в FrameEndRTHandle значение FCoreDelegates::OnEndFrameRT.AddLambda([this]() { const FTimespan Time = FTimespan::FromSeconds(FPlatformTime::Seconds()); while (FetchMetadata(Time)) ; // Potential improvement: limit how much metadata is processed, to avoid appearing to lock up due to a metadata flood FetchVideo(Time); })
130   Ветка препроцессора — #if UE_EDITOR
133     Вызывает FCoreDelegates::OnPreExit.AddSPLambda(this, [This=this]() { This->Shutdown(); FCoreDelegates::OnPreExit.RemoveAll(This); })
140     Вызывает FEditorDelegates::PrePIEEnded.AddSPLambda(this, [This=this](const bool) { This->Shutdown(); FEditorDelegates::PrePIEEnded.RemoveAll(This); })
148 Возвращает true
```

<a id="sym-461716"></a>

## FNDIStreamReceiver::Initialize::__anon0483b10c0102

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 122 · function

```
FNDIStreamReceiver::Initialize::__anon0483b10c0102()
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [this]
123 Объявляет — const FTimespan Time = FTimespan::FromSeconds(FPlatformTime::Seconds());
125 Цикл с условием — while (FetchMetadata(Time))
126   Операция — ;
127 Вызывает FetchVideo(Time)
```

<a id="sym-461717"></a>

## FNDIStreamReceiver::Initialize::__anon0483b10c0202

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 134 · function

```
FNDIStreamReceiver::Initialize::__anon0483b10c0202()
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [This=this]
135 Вызывает This->Shutdown()
136 Вызывает FCoreDelegates::OnPreExit.RemoveAll(This)
```

<a id="sym-461718"></a>

## FNDIStreamReceiver::Initialize::__anon0483b10c0302

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 141 · function

```
FNDIStreamReceiver::Initialize::__anon0483b10c0302(const bool)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [This=this]
142 Вызывает This->Shutdown()
143 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(This)
```

<a id="sym-461719"></a>

## FNDIStreamReceiver::StartConnection

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 151 · function

```
void FNDIStreamReceiver::StartConnection()
```

AST · строки 151–189

```
153 Объявляет — FScopeLock RenderLock(&RenderSyncContext);
154 Объявляет — FScopeLock AudioLock(&AudioSyncContext);
155 Объявляет — FScopeLock MetadataLock(&MetadataSyncContext);
157 Если (SourceSettings.IsValid())
160   Объявляет — NDIlib_recv_create_v3_t ReceiveSettings;
161   Записывает в ReceiveSettings.allow_video_fields значение true
162   Записывает в ReceiveSettings.bandwidth значение UE::NDIStreamReceiver::Private::GetNDIBandwidth(SourceSettings.Bandwidth)
163   Записывает в ReceiveSettings.color_format значение UE::NDIStreamReceiver::Private::GetNDIRecvColorFormat()
166   Объявляет — NDIlib_source_t SourceInfo;
168   Объявляет — const FUtf8String SourceNameUtf8 = StringCast<UTF8CHAR>(*SourceSettings.SourceName).Get();
169   Объявляет — const FUtf8String UrlUtf8;
170   Записывает в SourceInfo.p_ndi_name значение reinterpret_cast<const char*>(*SourceNameUtf8)
171   Записывает в SourceInfo.p_url_address значение reinterpret_cast<const char*>(*UrlUtf8)
174   Объявляет — NDIlib_recv_instance_type* NewReceiveInstance = NdiLib->Lib->recv_create_v3(&ReceiveSettings);
175   Вызывает NdiLib->Lib->recv_connect(NewReceiveInstance, &SourceInfo)
178   Вызывает StopConnection()
181   Записывает в ReceiveInstance значение NewReceiveInstance
184   Если (bUseFrameSync)
186     Записывает в FrameSyncInstance значение NdiLib->Lib->framesync_create(ReceiveInstance)
```

<a id="sym-461720"></a>

## FNDIStreamReceiver::StopConnection

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 191 · function

```
void FNDIStreamReceiver::StopConnection()
```

AST · строки 191–210

```
193 Объявляет — FScopeLock RenderLock(&RenderSyncContext);
194 Объявляет — FScopeLock AudioLock(&AudioSyncContext);
195 Объявляет — FScopeLock MetadataLock(&MetadataSyncContext);
198 Если (FrameSyncInstance != nullptr)
200   Вызывает NdiLib->Lib->framesync_destroy(FrameSyncInstance)
201   Записывает в FrameSyncInstance значение nullptr
205 Если (ReceiveInstance != nullptr)
207   Вызывает NdiLib->Lib->recv_destroy(ReceiveInstance)
208   Записывает в ReceiveInstance значение nullptr
```

<a id="sym-461721"></a>

## FNDIStreamReceiver::ChangeConnection

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 212 · function

```
void FNDIStreamReceiver::ChangeConnection(const FNDISourceSettings & InSourceSettings)
```

AST · строки 212–249

```
215 Объявляет — FScopeLock RenderLock(&RenderSyncContext);
216 Объявляет — FScopeLock AudioLock(&AudioSyncContext);
217 Объявляет — FScopeLock MetadataLock(&MetadataSyncContext);
220 Если (ReceiveInstance != nullptr)
223   Если (SourceSettings != InSourceSettings)
225     Объявляет — bool bSettingsChanged = false;
226     Если (SourceSettings.SourceName != InSourceSettings.SourceName || SourceSettings.Bandwidth != InSourceSettings.Bandwidth)
229       Записывает в bSettingsChanged значение true
232     Записывает в SourceSettings значение InSourceSettings
234     Если (SourceSettings.IsValid())
236       Если (bSettingsChanged || !ReceiveInstance || (bUseFrameSync && !FrameSyncInstance))
239         Вызывает StartConnection()
242     Иначе
245       Вызывает StopConnection()
```

<a id="sym-461722"></a>

## FNDIStreamReceiver::GetAudioChannels

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 251 · function

```
int32 FNDIStreamReceiver::GetAudioChannels()
```

AST · строки 251–277

```
253 Объявляет — FScopeLock Lock(&AudioSyncContext);
255 Объявляет — int32 NumChannels = 0;
257 Если (SourceSettings.bCaptureAudio)
259   Если (bUseFrameSync && FrameSyncInstance)
261     Объявляет — int AvailableNumFrames = NdiLib->Lib->framesync_audio_queue_depth(FrameSyncInstance);
263     Если (AvailableNumFrames > 0)
265       Объявляет — NDIlib_audio_frame_v2_t AudioFrame;
266       Вызывает NdiLib->Lib->framesync_capture_audio(FrameSyncInstance, &AudioFrame, 0, 0, 0)
267       Записывает в NumChannels значение AudioFrame.no_channels
270   Иначе
272     Записывает в NumChannels значение LastNumAudioChannels
276 Возвращает NumChannels
```

<a id="sym-461723"></a>

## FNDIStreamReceiver::SetSyncTimecodeToSource

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 279 · function

```
void FNDIStreamReceiver::SetSyncTimecodeToSource(bool bInSyncTimecodeToSource)
```

Выполняет присваивание bSyncTimecodeToSource из bInSyncTimecodeToSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в bSyncTimecodeToSource значение bInSyncTimecodeToSource
```

<a id="sym-461724"></a>

## FNDIStreamReceiver::SendMetadataFrame

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 284 · function

```
void FNDIStreamReceiver::SendMetadataFrame(const FString & Data)
```

AST · строки 284–298

```
286 Объявляет — FScopeLock Lock(&MetadataSyncContext);
288 Если (ReceiveInstance != nullptr)
290   Объявляет — NDIlib_metadata_frame_t Metadata;
291   Объявляет — std::string DataStr(TCHAR_TO_UTF8(*Data));
292   Записывает в Metadata.p_data значение const_cast<char*>(DataStr.c_str())
293   Записывает в Metadata.length значение DataStr.length()
294   Записывает в Metadata.timecode значение FDateTime::Now().GetTimeOfDay().GetTicks()
296   Вызывает NdiLib->Lib->recv_send_metadata(ReceiveInstance, &Metadata)
```

<a id="sym-461725"></a>

## FNDIStreamReceiver::SendMetadataFrameAttr

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 300 · function

```
void FNDIStreamReceiver::SendMetadataFrameAttr(const FString & InElement,const FString & InElementData)
```

AST · строки 300–304

```
302 Объявляет — FString Data = "<" + InElement + ">" + InElementData + "</" + InElement + ">";
303 Вызывает SendMetadataFrame(Data)
```

<a id="sym-461726"></a>

## FNDIStreamReceiver::SendMetadataFrameAttrs

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 306 · function

```
void FNDIStreamReceiver::SendMetadataFrameAttrs(const FString & InElement,const TMap<FString,FString> & InAttributes)
```

AST · строки 306–319

```
308 Объявляет — FString Data = "<" + InElement;
310 Перебор — for (const TPair<FString, FString>& Attribute : InAttributes)
312   Обновляет Data операцией += с " " + Attribute.Key + "=\"" + Attribute.Value + "\""
313   Обновляет Data операцией += с " " + Attribute.Key + "=\"" + Attribute.Value + "\""
316 Обновляет Data операцией += с "/>"
318 Вызывает SendMetadataFrame(Data)
```

<a id="sym-461727"></a>

## FNDIStreamReceiver::Shutdown

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 321 · function

```
void FNDIStreamReceiver::Shutdown()
```

AST · строки 321–353

```
324 Вызывает FCoreDelegates::OnEndFrameRT.Remove(FrameEndRTHandle)
325 Вызывает FrameEndRTHandle.Reset()
328 Объявляет — FScopeLock RenderLock(&RenderSyncContext);
329 Объявляет — FScopeLock AudioLock(&AudioSyncContext);
330 Объявляет — FScopeLock MetadataLock(&MetadataSyncContext);
332 Если (ReceiveInstance != nullptr)
334   Если (FrameSyncInstance != nullptr)
336     Вызывает NdiLib->Lib->framesync_destroy(FrameSyncInstance)
337     Записывает в FrameSyncInstance значение nullptr
340   Вызывает NdiLib->Lib->recv_destroy(ReceiveInstance)
341   Записывает в ReceiveInstance значение nullptr
346 Вызывает SetIsCurrentlyConnected(/*bInConnected*/ false, /*bInDelayBroadcastEvents*/ false)
348 Записывает в SourceSettings значение FNDISourceSettings()
349 Записывает в PerformanceData значение FNDIMediaReceiverPerformanceData()
350 Записывает в FrameRate значение FFrameRate(60, 1)
351 Записывает в Resolution значение FIntPoint(0, 0)
352 Записывает в Timecode значение FTimecode(0, FrameRate, true, true)
```

<a id="sym-461728"></a>

## FNDIStreamReceiver::FetchVideo

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 355 · function

```
bool FNDIStreamReceiver::FetchVideo(const FTimespan & InTime)
```

AST · строки 355–451

```
361 Объявляет — FScopeLock Lock(&RenderSyncContext);
364 Если (!SourceSettings.bCaptureVideo || (bUseFrameSync && !FrameSyncInstance) || !ReceiveInstance)
366   Возвращает false
369 Объявляет — NDIlib_video_frame_v2_t VideoFrame;
371 Если (bUseFrameSync && FrameSyncInstance)
373   Вызывает NdiLib->Lib->framesync_capture_video(FrameSyncInstance, &VideoFrame, NDIlib_frame_format_type_progressive)
375 Иначе
377   Объявляет — const NDIlib_frame_type_e FrameType = NdiLib->Lib->recv_capture_v2(ReceiveInstance, &VideoFrame, nullptr, nullptr, 0);
378   Если (FrameType != NDIlib_frame_type_video)
380     Возвращает false
385 Вызывает GatherPerformanceMetrics()
387 Объявляет — bool bFrameReceived = false;
389 Если (VideoFrame.p_data)
392   Вызывает SetIsCurrentlyConnected(/*bInConnected*/ true)
395   Записывает в FrameRate.Numerator значение VideoFrame.frame_rate_N
396   Записывает в FrameRate.Denominator значение VideoFrame.frame_rate_D
399   Записывает в Resolution.X значение VideoFrame.xres
400   Записывает в Resolution.Y значение VideoFrame.yres
402   Если (bSyncTimecodeToSource)
405     Объявляет — int64_t SourceTime = VideoFrame.timecode % 864000000000;
406     Записывает в Timecode значение UE::NDIStreamReceiver::Private::ToTimecode(SourceTime, FrameRate)
408   Иначе
411     Объявляет — int64_t SystemTime = FDateTime::Now().GetTimeOfDay().GetTicks();
412     Записывает в Timecode значение UE::NDIStreamReceiver::Private::ToTimecode(SystemTime, FrameRate)
421   Если ((VideoFrame.timestamp == NDIlib_recv_timestamp_undefined) || (VideoFrame.timestamp != LastFrameTimestamp) || (VideoFrame.frame_format_type != LastFrameFormatType))
425     Записывает в bFrameReceived значение true
427     Записывает в LastFrameTimestamp значение VideoFrame.timestamp
428     Записывает в LastFrameFormatType значение VideoFrame.frame_format_type
430     Вызывает OnVideoFrameReceived.Broadcast(this, VideoFrame, InTime)
432     Если (VideoFrame.p_metadata)
434       Объявляет — FString Data(UTF8_TO_TCHAR(VideoFrame.p_metadata));
435       Вызывает OnMetaDataReceived.Broadcast(this, Data, true)
441 Если (bUseFrameSync && FrameSyncInstance)
443   Вызывает NdiLib->Lib->framesync_free_video(FrameSyncInstance, &VideoFrame)
445 Иначе
447   Вызывает NdiLib->Lib->recv_free_video_v2(ReceiveInstance, &VideoFrame)
450 Возвращает bFrameReceived
```

<a id="sym-461729"></a>

## FNDIStreamReceiver::FetchAudio

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 453 · function

```
bool FNDIStreamReceiver::FetchAudio(const FTimespan & InTime)
```

AST · строки 453–507

```
455 Объявляет — FScopeLock Lock(&AudioSyncContext);
457 Если (!SourceSettings.bCaptureAudio || (bUseFrameSync && !FrameSyncInstance) || !ReceiveInstance)
459   Возвращает false
462 Объявляет — NDIlib_audio_frame_v2_t AudioFrame;
464 Если (bUseFrameSync && FrameSyncInstance)
467   Объявляет — int NumSamples = NdiLib->Lib->framesync_audio_queue_depth(FrameSyncInstance);
468   Вызывает NdiLib->Lib->framesync_capture_audio(FrameSyncInstance, &AudioFrame, 0, 0, NumSamples)
470 Иначе
472   Объявляет — const NDIlib_frame_type_e FrameType = NdiLib->Lib->recv_capture_v2(ReceiveInstance, nullptr, &AudioFrame, nullptr, 0);
473   Если (FrameType != NDIlib_frame_type_audio)
475     Возвращает false
479 Объявляет — bool bFrameReceived = false;
481 Если (AudioFrame.p_data)
484   Вызывает SetIsCurrentlyConnected(/*bInConnected*/ true)
486   Объявляет — const int32 NumAvailableSamples = AudioFrame.no_samples * AudioFrame.no_channels;
488   Если (NumAvailableSamples > 0)
490     Записывает в LastNumAudioChannels значение AudioFrame.no_channels
491     Записывает в bFrameReceived значение true
492     Вызывает OnAudioFrameReceived.Broadcast(this, AudioFrame, InTime)
497 Если (bUseFrameSync && FrameSyncInstance)
499   Вызывает NdiLib->Lib->framesync_free_audio(FrameSyncInstance, &AudioFrame)
501 Иначе
503   Вызывает NdiLib->Lib->recv_free_audio_v2(ReceiveInstance, &AudioFrame)
506 Возвращает bFrameReceived
```

<a id="sym-461730"></a>

## FNDIStreamReceiver::FetchMetadata

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 509 · function

```
bool FNDIStreamReceiver::FetchMetadata(const FTimespan & InTime)
```

AST · строки 509–541

```
511 Объявляет — FScopeLock Lock(&MetadataSyncContext);
513 Объявляет — bool bFrameReceived = false;
515 Если (ReceiveInstance != nullptr)
517   Объявляет — NDIlib_metadata_frame_t MetadataFrame;
518   Объявляет — NDIlib_frame_type_e FrameType = NdiLib->Lib->recv_capture_v3(ReceiveInstance, nullptr, nullptr, &MetadataFrame, 0);
519   Если (FrameType == NDIlib_frame_type_metadata)
521     Если (MetadataFrame.p_data)
524       Вызывает SetIsCurrentlyConnected(/*bInConnected*/ true)
526       Если (MetadataFrame.length > 0)
528         Записывает в bFrameReceived значение true
529         Вызывает OnMetadataFrameReceived.Broadcast(this, MetadataFrame, InTime)
531         Объявляет — FString Data(UTF8_TO_TCHAR(MetadataFrame.p_data));
532         Вызывает OnMetaDataReceived.Broadcast(this, Data, false)
536     Вызывает NdiLib->Lib->recv_free_metadata(ReceiveInstance, &MetadataFrame)
540 Возвращает bFrameReceived
```

<a id="sym-461731"></a>

## FNDIStreamReceiver::SetIsCurrentlyConnected

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 543 · function

```
void FNDIStreamReceiver::SetIsCurrentlyConnected(bool bInConnected,bool bInDelayBroadcastEvents)
```

AST · строки 543–584

```
545 Если (bInConnected != bIsCurrentlyConnected)
547   Объявляет — FScopeLock Lock(&ConnectionSyncContext);
549   Если (bInConnected != bIsCurrentlyConnected)
551     Записывает в bIsCurrentlyConnected значение bInConnected
552     Если (bInDelayBroadcastEvents)
555       Объявляет — TWeakPtr<FNDIStreamReceiver> WeakSelf = AsShared();
556       Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSelf, bInConnected]() { if (TSharedPtr<FNDIStreamReceiver> Self = WeakSelf.Pin()) { if (bInConnected) { Self->OnConnected.Broadcast(Self.Get()); } else { Self->OnDisconnected.Broadcast(Self.Get()); } } })
571     Иначе
573       Если (bInConnected)
575         Вызывает OnConnected.Broadcast(this)
577       Иначе
579         Вызывает OnDisconnected.Broadcast(this)
```

<a id="sym-461732"></a>

## FNDIStreamReceiver::SetIsCurrentlyConnected::__anon0483b10c0402

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 557 · function

```
FNDIStreamReceiver::SetIsCurrentlyConnected::__anon0483b10c0402()
```

Лямбда AST · строки 557–569

```
556 Захват лямбды — [WeakSelf, bInConnected]
558 Если (TSharedPtr<FNDIStreamReceiver> Self = WeakSelf.Pin())
560   Если (bInConnected)
562     Вызывает Self->OnConnected.Broadcast(Self.Get())
564   Иначе
566     Вызывает Self->OnDisconnected.Broadcast(Self.Get())
```

<a id="sym-461733"></a>

## FNDIStreamReceiver::GatherPerformanceMetrics

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 586 · function

```
void FNDIStreamReceiver::GatherPerformanceMetrics()
```

AST · строки 586–602

```
589 Объявляет — NDIlib_recv_performance_t stable_performance;
590 Объявляет — NDIlib_recv_performance_t dropped_performance;
593 Вызывает NdiLib->Lib->recv_get_performance(ReceiveInstance, &stable_performance, &dropped_performance)
596 Записывает в PerformanceData.AudioFrames значение stable_performance.audio_frames
597 Записывает в PerformanceData.DroppedAudioFrames значение dropped_performance.audio_frames
598 Записывает в PerformanceData.DroppedMetadataFrames значение dropped_performance.metadata_frames
599 Записывает в PerformanceData.DroppedVideoFrames значение dropped_performance.video_frames
600 Записывает в PerformanceData.MetadataFrames значение stable_performance.metadata_frames
601 Записывает в PerformanceData.VideoFrames значение stable_performance.video_frames
```

<a id="sym-461734"></a>

## FNDIStreamReceiver::GetPerformanceData

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 604 · function

```
FNDIMediaReceiverPerformanceData FNDIStreamReceiver::GetPerformanceData() const
```

AST · строки 604–608

```
606 Объявляет — FScopeLock Lock(&RenderSyncContext);
607 Возвращает PerformanceData
```

<a id="sym-461735"></a>

## FNDIStreamReceiver::GetIsCurrentlyConnected

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 610 · function

```
bool FNDIStreamReceiver::GetIsCurrentlyConnected() const
```

AST · строки 610–618

```
613 Если (ReceiveInstance != nullptr)
615   Возвращает NdiLib->Lib->recv_get_no_connections(ReceiveInstance) > 0 ? true : false
617 Возвращает false
```

<a id="sym-461736"></a>

## FNDIStreamReceiver::GetCurrentSourceSettings

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 620 · function

```
const FNDISourceSettings & FNDIStreamReceiver::GetCurrentSourceSettings() const
```

Границы Ctags · строки 620–623

```
622 Возвращает SourceSettings
```

<a id="sym-461737"></a>

## FNDIStreamReceiver::GetCurrentTimecode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 625 · function

```
const FTimecode & FNDIStreamReceiver::GetCurrentTimecode() const
```

Границы Ctags · строки 625–628

```
627 Возвращает Timecode
```

<a id="sym-461738"></a>

## FNDIStreamReceiver::GetCurrentFrameRate

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 630 · function

```
const FFrameRate & FNDIStreamReceiver::GetCurrentFrameRate() const
```

Границы Ctags · строки 630–633

```
632 Возвращает FrameRate
```

<a id="sym-461739"></a>

## FNDIStreamReceiver::GetCurrentResolution

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.cpp, строка 635 · function

```
const FIntPoint & FNDIStreamReceiver::GetCurrentResolution() const
```

Границы Ctags · строки 635–638

```
637 Возвращает Resolution
```

<a id="sym-461740"></a>

## FNDIStreamReceiver::FNDIStreamReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 20 · prototype

```
FNDIStreamReceiver::FNDIStreamReceiver(const TSharedPtr<FNDIMediaRuntimeLibrary> & InNdiLib)
```

[Разбор связанной реализации](symbols-0462.md#sym-461713)

<a id="sym-461741"></a>

## FNDIStreamReceiver::~FNDIStreamReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 21 · prototype

```
FNDIStreamReceiver::~FNDIStreamReceiver()
```

[Разбор связанной реализации](symbols-0462.md#sym-461714)

<a id="sym-461742"></a>

## FNDIStreamReceiver::Initialize

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 37 · prototype

```
bool FNDIStreamReceiver::Initialize(const FNDISourceSettings & InSourceSettings,ECaptureMode InCaptureMode)
```

[Разбор связанной реализации](symbols-0462.md#sym-461715)

Комментарий исходника

```
Initialize the stream receiver.
If the source settings are valid, it will start the connection.
```

<a id="sym-461743"></a>

## FNDIStreamReceiver::StartConnection

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 42 · prototype

```
void FNDIStreamReceiver::StartConnection()
```

[Разбор связанной реализации](symbols-0462.md#sym-461719)

Комментарий исходника

```
Attempt to (re-)start the connection
```

<a id="sym-461744"></a>

## FNDIStreamReceiver::StopConnection

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 47 · prototype

```
void FNDIStreamReceiver::StopConnection()
```

[Разбор связанной реализации](symbols-0462.md#sym-461720)

Комментарий исходника

```
Stop the connection
```

<a id="sym-461745"></a>

## FNDIStreamReceiver::ChangeConnection

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 52 · prototype

```
void FNDIStreamReceiver::ChangeConnection(const FNDISourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0462.md#sym-461721)

Комментарий исходника

```
Attempts to change the connection to another NDI sender source
```

<a id="sym-461746"></a>

## FNDIStreamReceiver::GetAudioChannels

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 55 · prototype

```
int32 FNDIStreamReceiver::GetAudioChannels()
```

[Разбор связанной реализации](symbols-0462.md#sym-461722)

Комментарий исходника

```
Peek the audio stream to retrieve the number of audio channels.
```

<a id="sym-461747"></a>

## FNDIStreamReceiver::SetSyncTimecodeToSource

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 58 · prototype

```
void FNDIStreamReceiver::SetSyncTimecodeToSource(bool bInSyncTimecodeToSource)
```

[Разбор связанной реализации](symbols-0462.md#sym-461723)

Комментарий исходника

```
Sets whether the timecode should be synced to the Source Timecode value or the engine's.
```

<a id="sym-461748"></a>

## FNDIStreamReceiver::SendMetadataFrame

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 64 · prototype

```
void FNDIStreamReceiver::SendMetadataFrame(const FString & InData)
```

[Разбор связанной реализации](symbols-0462.md#sym-461724)

Комментарий исходника

```
This will send a metadata frame to the sender
The data is expected to be valid XML
```

<a id="sym-461749"></a>

## FNDIStreamReceiver::SendMetadataFrameAttr

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 70 · prototype

```
void FNDIStreamReceiver::SendMetadataFrameAttr(const FString & InElement,const FString & InElementData)
```

[Разбор связанной реализации](symbols-0462.md#sym-461725)

Комментарий исходника

```
This will send a metadata frame to the sender
The data will be formatted as: <Element>ElementData</Element>
```

<a id="sym-461750"></a>

## FNDIStreamReceiver::SendMetadataFrameAttrs

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 76 · prototype

```
void FNDIStreamReceiver::SendMetadataFrameAttrs(const FString & InElement,const TMap<FString,FString> & InAttributes)
```

[Разбор связанной реализации](symbols-0462.md#sym-461726)

Комментарий исходника

```
This will send a metadata frame to the sender
The data will be formatted as: <Element Key0="Value0" Key1="Value1" Keyn="Valuen"/>
```

<a id="sym-461751"></a>

## FNDIStreamReceiver::Shutdown

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 81 · prototype

```
void FNDIStreamReceiver::Shutdown()
```

[Разбор связанной реализации](symbols-0462.md#sym-461727)

Комментарий исходника

```
Attempts to immediately stop receiving frames.
```

<a id="sym-461752"></a>

## FNDIStreamReceiver::FetchVideo

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 88 · prototype

```
bool FNDIStreamReceiver::FetchVideo(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461728)

Комментарий исходника

```
Attempts to capture a frame from the connected source.  If a new frame is captured, broadcast it to
interested receivers through the receive event.  Returns true if new data was captured.
@param InTime Engine provided Sample time
```

<a id="sym-461753"></a>

## FNDIStreamReceiver::FetchAudio

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 89 · prototype

```
bool FNDIStreamReceiver::FetchAudio(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461729)

<a id="sym-461754"></a>

## FNDIStreamReceiver::FetchMetadata

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 90 · prototype

```
bool FNDIStreamReceiver::FetchMetadata(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461730)

<a id="sym-461755"></a>

## FNDIStreamReceiver::GetCurrentFrameRate

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 93 · prototype

```
const FFrameRate & FNDIStreamReceiver::GetCurrentFrameRate() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461738)

Комментарий исходника

```
Returns the current framerate of the connected source
```

<a id="sym-461756"></a>

## FNDIStreamReceiver::GetCurrentResolution

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 96 · prototype

```
const FIntPoint & FNDIStreamReceiver::GetCurrentResolution() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461739)

Комментарий исходника

```
Returns the current resolution of the connected source
```

<a id="sym-461757"></a>

## FNDIStreamReceiver::GetCurrentTimecode

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 99 · prototype

```
const FTimecode & FNDIStreamReceiver::GetCurrentTimecode() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461737)

Комментарий исходника

```
Returns the current timecode of the connected source
```

<a id="sym-461758"></a>

## FNDIStreamReceiver::GetCurrentSourceSettings

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 102 · prototype

```
const FNDISourceSettings & FNDIStreamReceiver::GetCurrentSourceSettings() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461736)

Комментарий исходника

```
Returns the current connection information of the connected source
```

<a id="sym-461759"></a>

## FNDIStreamReceiver::GetPerformanceData

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 105 · prototype

```
FNDIMediaReceiverPerformanceData FNDIStreamReceiver::GetPerformanceData() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461734)

Комментарий исходника

```
Returns the current performance data of the receiver while connected to the source
```

<a id="sym-461760"></a>

## FNDIStreamReceiver::GetIsCurrentlyConnected

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 108 · prototype

```
bool FNDIStreamReceiver::GetIsCurrentlyConnected() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461735)

Комментарий исходника

```
Returns a value indicating whether this object is currently connected to the sender source
```

<a id="sym-461761"></a>

## FNDIStreamReceiver::GetNdiLib

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 111 · function

```
FNDIMediaRuntimeLibrary * FNDIStreamReceiver::GetNdiLib() const
```

Возвращает результат NdiLib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает NdiLib.Get()
```

<a id="sym-461762"></a>

## FNDIStreamReceiver::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 120 · prototype

```
FNDIStreamReceiver::DECLARE_MULTICAST_DELEGATE_OneParam(FOnConnected,FNDIStreamReceiver *)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConnected,FNDIStreamReceiver *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-461763"></a>

## FNDIStreamReceiver::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 127 · prototype

```
FNDIStreamReceiver::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisconnected,FNDIStreamReceiver *)
```

Явное объявление · строки 127–127

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisconnected,FNDIStreamReceiver *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-461764"></a>

## FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 131 · prototype

```
FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnVideoFrameReceived,FNDIStreamReceiver *,const NDIlib_video_frame_v2_t &,const FTimespan &)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate called when a video frame is received.
```

<a id="sym-461765"></a>

## FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 135 · prototype

```
FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnAudioFrameReceived,FNDIStreamReceiver *,const NDIlib_audio_frame_v2_t &,const FTimespan &)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate called when an audio frame is received.
```

<a id="sym-461766"></a>

## FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 139 · prototype

```
FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnMetadataFrameReceived,FNDIStreamReceiver *,const NDIlib_metadata_frame_t &,const FTimespan &)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate called when a metadata frame is received.
```

<a id="sym-461767"></a>

## FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 143 · prototype

```
FNDIStreamReceiver::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnMetaDataReceived,FNDIStreamReceiver *,FString,bool)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate called when metadata is received (either from a metadata frame or attached to a video frame).
```

<a id="sym-461768"></a>

## FNDIStreamReceiver::SetIsCurrentlyConnected

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 152 · prototype

```
void FNDIStreamReceiver::SetIsCurrentlyConnected(bool bInConnected,bool bInDelayBroadcastEvents=true)
```

[Разбор связанной реализации](symbols-0462.md#sym-461731)

Комментарий исходника

```
Update the connection status and broadcast the events to delegates (OnConnected or OnDisconnected).
@param bInConnected New connection status.
@param bInDelayBroadcastEvents Broadcast events in game thread (if called from render thread).
```

<a id="sym-461769"></a>

## FNDIStreamReceiver::GatherPerformanceMetrics

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiver.h, строка 155 · prototype

```
void FNDIStreamReceiver::GatherPerformanceMetrics()
```

[Разбор связанной реализации](symbols-0462.md#sym-461733)

Комментарий исходника

```
Gathers the performance metrics of the connection to the remote source.
```

<a id="sym-461770"></a>

## FNDIStreamReceiverManager::FindReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.cpp, строка 7 · function

```
TSharedPtr<FNDIStreamReceiver> FNDIStreamReceiverManager::FindReceiver(const FString & InSourceName)
```

AST · строки 7–20

```
9 Перебор — for (const TWeakPtr<FNDIStreamReceiver>& ReceiverWeak : ReceiversWeak)
11   Если (TSharedPtr<FNDIStreamReceiver> Receiver = ReceiverWeak.Pin())
13     Если (Receiver->GetCurrentSourceSettings().SourceName == InSourceName)
15       Возвращает Receiver
19 Возвращает nullptr
```

<a id="sym-461771"></a>

## FNDIStreamReceiverManager::AddReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.cpp, строка 22 · function

```
bool FNDIStreamReceiverManager::AddReceiver(const TSharedPtr<FNDIStreamReceiver> & InReceiver)
```

AST · строки 22–31

```
24 Вызывает RemoveExpiredEntries()
25 Если (InReceiver && !FindReceiver(InReceiver->GetCurrentSourceSettings().SourceName))
27   Вызывает ReceiversWeak.Add(InReceiver)
28   Возвращает true
30 Возвращает false
```

<a id="sym-461772"></a>

## FNDIStreamReceiverManager::RemoveExpiredEntries

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.cpp, строка 33 · function

```
void FNDIStreamReceiverManager::RemoveExpiredEntries()
```

AST · строки 33–40

```
36 Вызывает ReceiversWeak.RemoveAll([](const TWeakPtr<FNDIStreamReceiver>& InReceiverWeak) { return !InReceiverWeak.IsValid(); })
```

<a id="sym-461773"></a>

## FNDIStreamReceiverManager::RemoveExpiredEntries::__anon542a51070102

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.cpp, строка 37 · function

```
FNDIStreamReceiverManager::RemoveExpiredEntries::__anon542a51070102(const TWeakPtr<FNDIStreamReceiver>& InReceiverWeak)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает !InReceiverWeak.IsValid()
```

<a id="sym-461774"></a>

## FNDIStreamReceiverManager::FindReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.h, строка 24 · prototype

```
TSharedPtr<FNDIStreamReceiver> FNDIStreamReceiverManager::FindReceiver(const FString & InSourceName)
```

[Разбор связанной реализации](symbols-0462.md#sym-461770)

Комментарий исходника

```
Finds a managed receiver for the given source.
@param InSourceName Source name of the receiver to find.
@return Found receiver, or null if none.
```

<a id="sym-461775"></a>

## FNDIStreamReceiverManager::AddReceiver

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.h, строка 30 · prototype

```
bool FNDIStreamReceiverManager::AddReceiver(const TSharedPtr<FNDIStreamReceiver> & InReceiver)
```

[Разбор связанной реализации](symbols-0462.md#sym-461771)

Комментарий исходника

```
The given receiver is going to be managed.
This function may fail if a receiver of the same source is already added.
```

<a id="sym-461776"></a>

## FNDIStreamReceiverManager::RemoveExpiredEntries

Plugins/Media/NDIMedia/Source/NDIMedia/Private/Player/NDIStreamReceiverManager.h, строка 33 · prototype

```
void FNDIStreamReceiverManager::RemoveExpiredEntries()
```

[Разбор связанной реализации](symbols-0462.md#sym-461772)

<a id="sym-461777"></a>

## UNDIMediaCapture::~UNDIMediaCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 19 · prototype

```
UNDIMediaCapture::~UNDIMediaCapture()
```

[Разбор связанной реализации](symbols-0462.md#sym-461524)

<a id="sym-461778"></a>

## UNDIMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 23 · prototype

```
void UNDIMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0462.md#sym-461526)

Комментарий исходника

```
~ Begin UMediaCapture
```

<a id="sym-461779"></a>

## UNDIMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 24 · prototype

```
void UNDIMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

[Разбор связанной реализации](symbols-0462.md#sym-461527)

<a id="sym-461780"></a>

## UNDIMediaCapture::InitializeCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 25 · prototype

```
bool UNDIMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0462.md#sym-461529)

<a id="sym-461781"></a>

## UNDIMediaCapture::PostInitializeCaptureViewport

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 26 · prototype

```
bool UNDIMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0462.md#sym-461530)

<a id="sym-461782"></a>

## UNDIMediaCapture::PostInitializeCaptureRenderTarget

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 27 · prototype

```
bool UNDIMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0462.md#sym-461531)

<a id="sym-461783"></a>

## UNDIMediaCapture::PostInitializeCaptureRHIResource

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 28 · prototype

```
bool UNDIMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

[Разбор связанной реализации](symbols-0462.md#sym-461532)

<a id="sym-461784"></a>

## UNDIMediaCapture::PostInitializeCaptureMediaTexture

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 29 · prototype

```
bool UNDIMediaCapture::PostInitializeCaptureMediaTexture(UMediaTexture * InMediaTexture)
```

[Разбор связанной реализации](symbols-0462.md#sym-461533)

<a id="sym-461785"></a>

## UNDIMediaCapture::UpdateAudioDeviceImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 30 · prototype

```
bool UNDIMediaCapture::UpdateAudioDeviceImpl(const FAudioDeviceHandle & InAudioDeviceHandle)
```

[Разбор связанной реализации](symbols-0462.md#sym-461534)

<a id="sym-461786"></a>

## UNDIMediaCapture::StopCaptureImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 31 · prototype

```
void UNDIMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0462.md#sym-461535)

<a id="sym-461787"></a>

## UNDIMediaCapture::SupportsAnyThreadCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 32 · prototype

```
bool UNDIMediaCapture::SupportsAnyThreadCapture() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461536)

<a id="sym-461788"></a>

## UNDIMediaCapture::ShouldAutoRecordCaptureStartedEvent

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 35 · prototype

```
bool UNDIMediaCapture::ShouldAutoRecordCaptureStartedEvent() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461537)

<a id="sym-461789"></a>

## UNDIMediaCapture::GetAnalyticsEventPrefix

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 36 · prototype

```
FString UNDIMediaCapture::GetAnalyticsEventPrefix() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461538)

<a id="sym-461790"></a>

## UNDIMediaCapture::StartNewCapture

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 41 · prototype

```
bool UNDIMediaCapture::StartNewCapture()
```

[Разбор связанной реализации](symbols-0462.md#sym-461539)

<a id="sym-461791"></a>

## UNDIMediaCapture::OnFrameCapturedImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaCapture.h, строка 44 · prototype

```
void UNDIMediaCapture::OnFrameCapturedImpl(const FCaptureBaseData & InBaseData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0462.md#sym-461528)

Комментарий исходника

```
Sends the captured buffer to NDI.
```

<a id="sym-461792"></a>

## UNDIMediaOutput::UNDIMediaOutput

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 58 · prototype

```
UNDIMediaOutput::UNDIMediaOutput(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0462.md#sym-461581)

<a id="sym-461793"></a>

## UNDIMediaOutput::Validate

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 142 · prototype

```
bool UNDIMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461582)

<a id="sym-461794"></a>

## UNDIMediaOutput::GetRequestedSize

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 143 · prototype

```
FIntPoint UNDIMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461583)

<a id="sym-461795"></a>

## UNDIMediaOutput::GetRequestedPixelFormat

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 144 · prototype

```
EPixelFormat UNDIMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461584)

<a id="sym-461796"></a>

## UNDIMediaOutput::GetConversionOperation

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 145 · prototype

```
EMediaCaptureConversionOperation UNDIMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461585)

<a id="sym-461797"></a>

## UNDIMediaOutput::GetDescriptionString

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 148 · prototype

```
FString UNDIMediaOutput::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461586)

<a id="sym-461798"></a>

## UNDIMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 149 · prototype

```
void UNDIMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461587)

<a id="sym-461799"></a>

## UNDIMediaOutput::CreateMediaCaptureImpl

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaOutput.h, строка 153 · prototype

```
UMediaCapture * UNDIMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0462.md#sym-461588)

<a id="sym-461800"></a>

## UNDIMediaSettings::UNDIMediaSettings

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSettings.h, строка 15 · prototype

```
UNDIMediaSettings::UNDIMediaSettings()
```

[Разбор связанной реализации](symbols-0462.md#sym-461589)

<a id="sym-461801"></a>

## UNDIMediaSettings::GetNDILibRedistUrl

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSettings.h, строка 37 · prototype

```
const TCHAR * UNDIMediaSettings::GetNDILibRedistUrl() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461590)

Комментарий исходника

```
Returns the current SDK's values for NDI Lib Redist url.
```

<a id="sym-461802"></a>

## UNDIMediaSource::UNDIMediaSource

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 22 · prototype

```
UNDIMediaSource::UNDIMediaSource()
```

[Разбор связанной реализации](symbols-0462.md#sym-461591)

Комментарий исходника

```
Default constructor.
```

<a id="sym-461803"></a>

## UNDIMediaSource::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 82 · prototype

```
UNDIMediaSource::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOptionChanged,UObject *,FPropertyChangedEvent &)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOptionChanged,UObject *,FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-461804"></a>

## UNDIMediaSource::GetMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 87 · prototype

```
bool UNDIMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461592)

Комментарий исходника

```
~ Begin IMediaOptions
```

<a id="sym-461805"></a>

## UNDIMediaSource::GetMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 88 · prototype

```
int64 UNDIMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461593)

<a id="sym-461806"></a>

## UNDIMediaSource::GetMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 89 · prototype

```
FString UNDIMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461594)

<a id="sym-461807"></a>

## UNDIMediaSource::HasMediaOption

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 90 · prototype

```
bool UNDIMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-0462.md#sym-461595)

<a id="sym-461808"></a>

## UNDIMediaSource::GetUrl

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 94 · prototype

```
FString UNDIMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461596)

Комментарий исходника

```
~ Begin UMediaSource
```

<a id="sym-461809"></a>

## UNDIMediaSource::Validate

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 95 · prototype

```
bool UNDIMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461597)

<a id="sym-461810"></a>

## UNDIMediaSource::PostLoad

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 99 · prototype

```
void UNDIMediaSource::PostLoad()
```

[Разбор связанной реализации](symbols-0462.md#sym-461598)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-461811"></a>

## UNDIMediaSource::SupportsFormatAutoDetection

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 100 · function

```
bool UNDIMediaSource::SupportsFormatAutoDetection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-461812"></a>

## UNDIMediaSource::PostEditChangeProperty

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 102 · prototype

```
void UNDIMediaSource::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0462.md#sym-461599)

<a id="sym-461813"></a>

## UNDIMediaSource::AssignDefaultConfiguration

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaSource.h, строка 108 · prototype

```
void UNDIMediaSource::AssignDefaultConfiguration()
```

[Разбор связанной реализации](symbols-0462.md#sym-461600)

Комментарий исходника

```
Assigns a default configuration if the current configuration is invalid.
```

<a id="sym-461814"></a>

## UNDIMediaTimecodeProvider::FetchTimecode

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaTimecodeProvider.h, строка 23 · prototype

```
bool UNDIMediaTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

[Разбор связанной реализации](symbols-0462.md#sym-461601)

Комментарий исходника

```
~ Begin UTimecodeProvider
```

<a id="sym-461815"></a>

## UNDIMediaTimecodeProvider::GetSynchronizationState

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaTimecodeProvider.h, строка 24 · prototype

```
ETimecodeProviderSynchronizationState UNDIMediaTimecodeProvider::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461602)

<a id="sym-461816"></a>

## UNDIMediaTimecodeProvider::Initialize

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaTimecodeProvider.h, строка 25 · prototype

```
bool UNDIMediaTimecodeProvider::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0462.md#sym-461603)

<a id="sym-461817"></a>

## UNDIMediaTimecodeProvider::Shutdown

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaTimecodeProvider.h, строка 26 · prototype

```
void UNDIMediaTimecodeProvider::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0462.md#sym-461607)

<a id="sym-461818"></a>

## UNDIMediaTimecodeProvider::BeginDestroy

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaTimecodeProvider.h, строка 30 · prototype

```
void UNDIMediaTimecodeProvider::BeginDestroy()
```

[Разбор связанной реализации](symbols-0462.md#sym-461608)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-461819"></a>

## UNDIMediaTimecodeProvider::ReleaseResources

Plugins/Media/NDIMedia/Source/NDIMedia/Public/NDIMediaTimecodeProvider.h, строка 44 · prototype

```
void UNDIMediaTimecodeProvider::ReleaseResources()
```

[Разбор связанной реализации](symbols-0462.md#sym-461609)

<a id="sym-461820"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetDisplayName

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.cpp, строка 10 · function

```
FText UAssetDefinition_NDIMediaOutput::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "NDI Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("AssetDisplayName", "NDI Media Output")
```

<a id="sym-461821"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetColor

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_NDIMediaOutput::GetAssetColor() const
```

AST · строки 15–19

```
18 Возвращает FLinearColor(FColor(98, 87, 255))
```

<a id="sym-461822"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetClass

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NDIMediaOutput::GetAssetClass() const
```

Возвращает результат UNDIMediaOutput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UNDIMediaOutput::StaticClass()
```

<a id="sym-461823"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NDIMediaOutput::GetAssetCategories() const
```

AST · строки 26–30

```
28 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, LOCTEXT("AssetDefinition_NDIMediaOutputSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
29 Возвращает Categories
```

<a id="sym-461824"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetDisplayName

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.h, строка 15 · prototype

```
FText UAssetDefinition_NDIMediaOutput::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461820)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-461825"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetColor

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_NDIMediaOutput::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461821)

<a id="sym-461826"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetClass

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_NDIMediaOutput::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461822)

<a id="sym-461827"></a>

## UAssetDefinition_NDIMediaOutput::GetAssetCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaOutput.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NDIMediaOutput::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461823)

<a id="sym-461828"></a>

## UAssetDefinition_NDIMediaSource::GetAssetDisplayName

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaSource.h, строка 14 · function

```
FText UAssetDefinition_NDIMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_NDIMediaSource", "NDI Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_NDIMediaSource", "NDI Media Source")
```

<a id="sym-461829"></a>

## UAssetDefinition_NDIMediaSource::GetAssetColor

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaSource.h, строка 16 · function

```
FLinearColor UAssetDefinition_NDIMediaSource::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает FLinearColor(FColor(98, 87, 255))
```

<a id="sym-461830"></a>

## UAssetDefinition_NDIMediaSource::GetAssetClass

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaSource.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NDIMediaSource::GetAssetClass() const
```

Возвращает результат UNDIMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UNDIMediaSource::StaticClass()
```

<a id="sym-461831"></a>

## UAssetDefinition_NDIMediaSource::GetAssetCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/AssetDefinition/AssetDefinition_NDIMediaSource.h, строка 18 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NDIMediaSource::GetAssetCategories() const
```

AST · строки 18–22

```
20 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_NDIMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
21 Возвращает Categories
```

<a id="sym-461832"></a>

## FNDIMediaSettingsCustomization::CustomizeDetails

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/Customization/NDIMediaSettingsCustomization.cpp, строка 14 · function

```
void FNDIMediaSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 14–29

```
16 Объявляет — const FString RedistUrl = GetDefault<UNDIMediaSettings>()->GetNDILibRedistUrl();
17 Объявляет — const FText ButtonLabel = LOCTEXT("DowloadNDIRuntime_Label", "Download NDI Runtime Library");
18 Объявляет — const FText ButtonTooltip = FText::Format(LOCTEXT("DowloadNDIRuntime_Tooltip", "Download NDI runtime library from \"{0}\""), FText::FromString(RedistUrl));
20 Объявляет — IDetailCategoryBuilder& LibraryCategory = InDetailBuilder.EditCategory("Library");
21 Операция — LibraryCategory.AddCustomRow(LOCTEXT("DowloadNDIRuntime_Row", "Download NDI Runtime Library")) [ SNew(SButton) .Text(ButtonLabel) .ToolTipText(ButtonTooltip) .HAlign(HAlign_Center) .OnClicked(this, &FNDIMediaSettingsCustomization::OnButtonClicked) ]
```

<a id="sym-461833"></a>

## FNDIMediaSettingsCustomization::OnButtonClicked

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/Customization/NDIMediaSettingsCustomization.cpp, строка 31 · function

```
FReply FNDIMediaSettingsCustomization::OnButtonClicked()
```

AST · строки 31–45

```
33 Объявляет — const FString RedistUrl = GetDefault<UNDIMediaSettings>()->GetNDILibRedistUrl();
35 Объявляет — const FText Message = FText::Format(LOCTEXT("DowloadNDIRuntime_Message", "Do you want to download NDI runtime library at \"{0}\"?"), FText::FromString(RedistUrl));
39 Если (FMessageDialog::Open(EAppMsgType::OkCancel, EAppReturnType::Ok, Message) == EAppReturnType::Ok)
41   Объявляет — FString URLResult = FString("");
42   Вызывает FPlatformProcess::LaunchURL(*RedistUrl, nullptr, &URLResult)
44 Возвращает FReply::Handled()
```

<a id="sym-461834"></a>

## FNDIMediaSettingsCustomization::CustomizeDetails

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/Customization/NDIMediaSettingsCustomization.h, строка 15 · prototype

```
void FNDIMediaSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0462.md#sym-461832)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-461835"></a>

## FNDIMediaSettingsCustomization::MakeInstance

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/Customization/NDIMediaSettingsCustomization.h, строка 23 · function

```
TSharedRef<IDetailCustomization> FNDIMediaSettingsCustomization::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShareable(new FNDIMediaSettingsCustomization())
```

<a id="sym-461836"></a>

## FNDIMediaSettingsCustomization::OnButtonClicked

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/Customization/NDIMediaSettingsCustomization.h, строка 29 · prototype

```
FReply FNDIMediaSettingsCustomization::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0462.md#sym-461833)

<a id="sym-461837"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaEditorModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogNDIMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-461838"></a>

## FNDIMediaEditorModule::StartupModule

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaEditorModule.cpp, строка 23 · function

```
void FNDIMediaEditorModule::StartupModule()
```

Передаёт управление RegisterStyle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает RegisterStyle()
```

<a id="sym-461839"></a>

## FNDIMediaEditorModule::ShutdownModule

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaEditorModule.cpp, строка 28 · function

```
void FNDIMediaEditorModule::ShutdownModule()
```

AST · строки 28–34

```
30 Если (!UObjectInitialized() && !IsEngineExitRequested())
32   Вызывает UnregisterStyle()
```

<a id="sym-461840"></a>

## FNDIMediaEditorModule::RegisterStyle

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaEditorModule.cpp, строка 38 · function

```
void FNDIMediaEditorModule::RegisterStyle()
```

AST · строки 38–54

```
40 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir() + "/";
41 Операция — #define IMAGE_BRUSH(RelativePath, ...) FSlateImageBrush(StyleInstance->RootToContentDir(RelativePath, TEXT(".png")), __VA_ARGS__)
43 Записывает в StyleInstance значение MakeUnique<FSlateStyleSet>(TEXT("NDIMediaIOStyle"))
44 Вызывает StyleInstance->SetContentRoot(ContentDir / TEXT("Editor/Icons/"))
46 Вызывает StyleInstance->Set("ClassThumbnail.NDIMediaOutput", new IMAGE_BRUSH("NDIMediaOutput_64x", FVector2D(64, 64)))
47 Вызывает StyleInstance->Set("ClassIcon.NDIMediaOutput", new IMAGE_BRUSH("NDIMediaOutput_20x", FVector2D(20, 20)))
48 Вызывает StyleInstance->Set("ClassThumbnail.NDIMediaSource", new IMAGE_BRUSH("NDIMediaOutput_64x", FVector2D(64, 64)))
49 Вызывает StyleInstance->Set("ClassIcon.NDIMediaSource", new IMAGE_BRUSH("NDIMediaOutput_20x", FVector2D(20, 20)))
51 Операция — #undef IMAGE_BRUSH
53 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance.Get())
```

<a id="sym-461841"></a>

## FNDIMediaEditorModule::UnregisterStyle

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaEditorModule.cpp, строка 57 · function

```
void FNDIMediaEditorModule::UnregisterStyle()
```

AST · строки 57–60

```
59 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance.Get())
```

<a id="sym-461842"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaEditorModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNDIMediaEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-461843"></a>

## UNDIMediaOutputFactory::UNDIMediaOutputFactory

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.cpp, строка 11 · function

```
UNDIMediaOutputFactory::UNDIMediaOutputFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UNDIMediaOutput::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
```

<a id="sym-461844"></a>

## UNDIMediaOutputFactory::FactoryCreateNew

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.cpp, строка 23 · function

```
UObject * UNDIMediaOutputFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<UNDIMediaOutput>(InParent, InClass, InName, Flags)
```

<a id="sym-461845"></a>

## UNDIMediaOutputFactory::GetMenuCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.cpp, строка 29 · function

```
uint32 UNDIMediaOutputFactory::GetMenuCategories() const
```

AST · строки 29–32

```
31 Возвращает EAssetTypeCategories::Media
```

<a id="sym-461846"></a>

## UNDIMediaOutputFactory::ShouldShowInNewMenu

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.cpp, строка 35 · function

```
bool UNDIMediaOutputFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-461847"></a>

## UNDIMediaOutputFactory::FactoryCreateNew

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.h, строка 18 · prototype

```
UObject * UNDIMediaOutputFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0462.md#sym-461844)

<a id="sym-461848"></a>

## UNDIMediaOutputFactory::GetMenuCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.h, строка 19 · prototype

```
uint32 UNDIMediaOutputFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461845)

<a id="sym-461849"></a>

## UNDIMediaOutputFactory::ShouldShowInNewMenu

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaOutputFactory.h, строка 20 · prototype

```
bool UNDIMediaOutputFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461846)

<a id="sym-461850"></a>

## UNDIMediaSourceFactory::UNDIMediaSourceFactory

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.cpp, строка 8 · function

```
UNDIMediaSourceFactory::UNDIMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в SupportedClass значение UNDIMediaSource::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-461851"></a>

## UNDIMediaSourceFactory::FactoryCreateNew

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.cpp, строка 16 · function

```
UObject * UNDIMediaSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 16–19

```
18 Возвращает NewObject<UNDIMediaSource>(InParent, InClass, InName, InFlags)
```

<a id="sym-461852"></a>

## UNDIMediaSourceFactory::GetMenuCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.cpp, строка 21 · function

```
uint32 UNDIMediaSourceFactory::GetMenuCategories() const
```

AST · строки 21–24

```
23 Возвращает EAssetTypeCategories::Media
```

<a id="sym-461853"></a>

## UNDIMediaSourceFactory::ShouldShowInNewMenu

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.cpp, строка 26 · function

```
bool UNDIMediaSourceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-461854"></a>

## UNDIMediaSourceFactory::UNDIMediaSourceFactory

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.h, строка 17 · prototype

```
UNDIMediaSourceFactory::UNDIMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0462.md#sym-461850)

<a id="sym-461855"></a>

## UNDIMediaSourceFactory::FactoryCreateNew

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.h, строка 20 · prototype

```
UObject * UNDIMediaSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0462.md#sym-461851)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-461856"></a>

## UNDIMediaSourceFactory::GetMenuCategories

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.h, строка 21 · prototype

```
uint32 UNDIMediaSourceFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461852)

<a id="sym-461857"></a>

## UNDIMediaSourceFactory::ShouldShowInNewMenu

Plugins/Media/NDIMedia/Source/NDIMediaEditor/Private/NDIMediaSourceFactory.h, строка 22 · prototype

```
bool UNDIMediaSourceFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0462.md#sym-461853)

<a id="sym-461858"></a>

## FNDIMediaShaderUYVAtoBGRAPS::ShouldCompilePermutation

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 23 · function

```
bool FNDIMediaShaderUYVAtoBGRAPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами InParameters.Platform, ERHIFeatureLevel::ES3_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает IsFeatureLevelSupported(InParameters.Platform, ERHIFeatureLevel::ES3_1)
```

<a id="sym-461859"></a>

## FNDIMediaShaderUYVAtoBGRAPS::FNDIMediaShaderUYVAtoBGRAPS

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 28 · function

```
FNDIMediaShaderUYVAtoBGRAPS::FNDIMediaShaderUYVAtoBGRAPS()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-461860"></a>

## FNDIMediaShaderUYVAtoBGRAPS::FNDIMediaShaderUYVAtoBGRAPS

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 31 · function

```
FNDIMediaShaderUYVAtoBGRAPS::FNDIMediaShaderUYVAtoBGRAPS(const ShaderMetaType::CompiledShaderInitializerType & InInitializer)
```

AST · строки 31–33

```
32 Инициализирует — : FGlobalShader(InInitializer)
33 Пустое тело функции.
```

<a id="sym-461861"></a>

## FNDIMediaShaderUYVAtoBGRAPS::FParameters::FParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 37 · function

```
FNDIMediaShaderUYVAtoBGRAPS::FParameters::FParameters(const TRefCountPtr<FRHITexture> & InYUVTexture,const TRefCountPtr<FRHITexture> & InAlphaTexture,const FIntPoint & InOutputSize,const FMatrix44f & InColorTransform,UE::Color::EEncoding InEncoding,const FMatrix44f & InCSTransform,MediaShaders::EToneMapMethod InToneMapMethod)
```

AST · строки 37–53

```
45 Инициализирует — : YUVTexture(InYUVTexture) , AlphaTexture(InAlphaTexture) , OutputSize(InOutputSize) , ColorTransform(InColorTransform) , Encoding(InEncoding) , CSTransform(InCSTransform) , ToneMapMethod(InToneMapMethod)
52 Пустое тело функции.
```

<a id="sym-461862"></a>

## FNDIMediaShaderUYVAtoBGRAPS::SetParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 64 · prototype

```
void FNDIMediaShaderUYVAtoBGRAPS::SetParameters(FRHIBatchedShaderParameters & InBatchedParameters,const FParameters & InParameters)
```

[Разбор связанной реализации](symbols-0462.md#sym-461877)

<a id="sym-461863"></a>

## FNDIMediaShaderP216toBGRAPS::ShouldCompilePermutation

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 76 · function

```
bool FNDIMediaShaderP216toBGRAPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами InParameters.Platform, ERHIFeatureLevel::ES3_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает IsFeatureLevelSupported(InParameters.Platform, ERHIFeatureLevel::ES3_1)
```

<a id="sym-461864"></a>

## FNDIMediaShaderP216toBGRAPS::FNDIMediaShaderP216toBGRAPS

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 81 · function

```
FNDIMediaShaderP216toBGRAPS::FNDIMediaShaderP216toBGRAPS()
```

AST · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-461865"></a>

## FNDIMediaShaderP216toBGRAPS::FNDIMediaShaderP216toBGRAPS

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 84 · function

```
FNDIMediaShaderP216toBGRAPS::FNDIMediaShaderP216toBGRAPS(const ShaderMetaType::CompiledShaderInitializerType & InInitializer)
```

AST · строки 84–86

```
85 Инициализирует — : FGlobalShader(InInitializer)
86 Пустое тело функции.
```

<a id="sym-461866"></a>

## FNDIMediaShaderP216toBGRAPS::FParameters::FParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 90 · function

```
FNDIMediaShaderP216toBGRAPS::FParameters::FParameters(const TRefCountPtr<FRHITexture> & InYTexture,const TRefCountPtr<FRHITexture> & InUVTexture,const FIntPoint & InOutputSize,const FMatrix44f & InColorTransform,UE::Color::EEncoding InEncoding,const FMatrix44f & InCSTransform,MediaShaders::EToneMapMethod InToneMapMethod)
```

AST · строки 90–106

```
98 Инициализирует — : YTexture(InYTexture) , UVTexture(InUVTexture) , OutputSize(InOutputSize) , ColorTransform(InColorTransform) , Encoding(InEncoding) , CSTransform(InCSTransform) , ToneMapMethod(InToneMapMethod)
105 Пустое тело функции.
```

<a id="sym-461867"></a>

## FNDIMediaShaderP216toBGRAPS::SetParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 117 · prototype

```
void FNDIMediaShaderP216toBGRAPS::SetParameters(FRHIBatchedShaderParameters & InBatchedParameters,const FParameters & InParameters)
```

[Разбор связанной реализации](symbols-0462.md#sym-461879)

<a id="sym-461868"></a>

## FNDIMediaShaderPA16toBGRAPS::ShouldCompilePermutation

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 129 · function

```
bool FNDIMediaShaderPA16toBGRAPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами InParameters.Platform, ERHIFeatureLevel::ES3_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает IsFeatureLevelSupported(InParameters.Platform, ERHIFeatureLevel::ES3_1)
```

<a id="sym-461869"></a>

## FNDIMediaShaderPA16toBGRAPS::FNDIMediaShaderPA16toBGRAPS

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 134 · function

```
FNDIMediaShaderPA16toBGRAPS::FNDIMediaShaderPA16toBGRAPS()
```

AST · строки 134–135

```
135 Пустое тело функции.
```

<a id="sym-461870"></a>

## FNDIMediaShaderPA16toBGRAPS::FNDIMediaShaderPA16toBGRAPS

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 137 · function

```
FNDIMediaShaderPA16toBGRAPS::FNDIMediaShaderPA16toBGRAPS(const ShaderMetaType::CompiledShaderInitializerType & InInitializer)
```

AST · строки 137–139

```
138 Инициализирует — : FGlobalShader(InInitializer)
139 Пустое тело функции.
```

<a id="sym-461871"></a>

## FNDIMediaShaderPA16toBGRAPS::FParameters::FParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 143 · function

```
FNDIMediaShaderPA16toBGRAPS::FParameters::FParameters(const TRefCountPtr<FRHITexture> & InYTexture,const TRefCountPtr<FRHITexture> & InUVTexture,const TRefCountPtr<FRHITexture> & InAlphaTexture,const FIntPoint & InOutputSize,const FMatrix44f & InColorTransform,UE::Color::EEncoding InEncoding,const FMatrix44f & InCSTransform,MediaShaders::EToneMapMethod InToneMapMethod)
```

AST · строки 143–161

```
152 Инициализирует — : YTexture(InYTexture) , UVTexture(InUVTexture) , AlphaTexture(InAlphaTexture) , OutputSize(InOutputSize) , ColorTransform(InColorTransform) , Encoding(InEncoding) , CSTransform(InCSTransform) , ToneMapMethod(InToneMapMethod)
160 Пустое тело функции.
```

<a id="sym-461872"></a>

## FNDIMediaShaderPA16toBGRAPS::SetParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Internal/NDIMediaShaders.h, строка 173 · prototype

```
void FNDIMediaShaderPA16toBGRAPS::SetParameters(FRHIBatchedShaderParameters & InBatchedParameters,const FParameters & InParameters)
```

[Разбор связанной реализации](symbols-0462.md#sym-461881)

<a id="sym-461873"></a>

## FNDIMediaRenderingModule::StartupModule

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaRenderingModule.cpp, строка 10 · function

```
void FNDIMediaRenderingModule::StartupModule()
```

AST · строки 10–14

```
12 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NDIMedia"))->GetBaseDir(), TEXT("Shaders"));
13 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/NDIMedia"), PluginShaderDir)
```

<a id="sym-461874"></a>

## IMPLEMENT_MODULE

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaRenderingModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FNDIMediaRenderingModule,NDIMediaRendering)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-461875"></a>

## FNDIMediaRenderingModule::StartupModule

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaRenderingModule.h, строка 14 · prototype

```
void FNDIMediaRenderingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0462.md#sym-461873)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-461876"></a>

## SHADER_PARAMETER

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaShaders.cpp, строка 8 · prototype

```
FNDIMediaUYVYAConvertUB, SHADER_PARAMETER(uint32,InputWidth)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-461877"></a>

## FNDIMediaShaderUYVAtoBGRAPS::SetParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaShaders.cpp, строка 26 · function

```
void FNDIMediaShaderUYVAtoBGRAPS::SetParameters(FRHIBatchedShaderParameters & InBatchedParameters,const FParameters & InParameters)
```

AST · строки 26–46

```
28 Объявляет — FNDIMediaUYVYAConvertUB UB;
30 Записывает в UB.InputWidth значение InParameters.YUVTexture->GetSizeX()
31 Записывает в UB.InputHeight значение InParameters.YUVTexture->GetSizeY()
32 Записывает в UB.OutputWidth значение InParameters.OutputSize.X
33 Записывает в UB.OutputHeight значение InParameters.OutputSize.Y
34 Записывает в UB.ColorTransform значение InParameters.ColorTransform
35 Записывает в UB.CSTransform значение InParameters.CSTransform
36 Записывает в UB.EOTF значение static_cast<uint32>(InParameters.Encoding)
37 Записывает в UB.ToneMapMethod значение static_cast<uint32>(InParameters.ToneMapMethod)
38 Записывает в UB.YUVTexture значение InParameters.YUVTexture
39 Записывает в UB.AlphaTexture значение InParameters.AlphaTexture
40 Записывает в UB.SamplerB значение TStaticSamplerState<SF_Bilinear>::GetRHI()
41 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
44 Объявляет — TUniformBufferRef<FNDIMediaUYVYAConvertUB> Data = TUniformBufferRef<FNDIMediaUYVYAConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
45 Вызывает SetUniformBufferParameter(InBatchedParameters, GetUniformBufferParameter<FNDIMediaUYVYAConvertUB>(), Data)
```

<a id="sym-461878"></a>

## SHADER_PARAMETER

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaShaders.cpp, строка 49 · prototype

```
FNDIMediaP216ConvertUB, SHADER_PARAMETER(uint32,OutputWidth)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-461879"></a>

## FNDIMediaShaderP216toBGRAPS::SetParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaShaders.cpp, строка 64 · function

```
void FNDIMediaShaderP216toBGRAPS::SetParameters(FRHIBatchedShaderParameters & InBatchedParameters,const FParameters & InParameters)
```

AST · строки 64–81

```
66 Объявляет — FNDIMediaP216ConvertUB UB;
68 Записывает в UB.OutputWidth значение InParameters.OutputSize.X
69 Записывает в UB.OutputHeight значение InParameters.OutputSize.Y
70 Записывает в UB.ColorTransform значение InParameters.ColorTransform
71 Записывает в UB.CSTransform значение InParameters.CSTransform
72 Записывает в UB.EOTF значение static_cast<uint32>(InParameters.Encoding)
73 Записывает в UB.ToneMapMethod значение static_cast<uint32>(InParameters.ToneMapMethod)
74 Записывает в UB.YTexture значение InParameters.YTexture
75 Записывает в UB.UVTexture значение InParameters.UVTexture
76 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
79 Объявляет — TUniformBufferRef<FNDIMediaP216ConvertUB> Data = TUniformBufferRef<FNDIMediaP216ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
80 Вызывает SetUniformBufferParameter(InBatchedParameters, GetUniformBufferParameter<FNDIMediaP216ConvertUB>(), Data)
```

<a id="sym-461880"></a>

## SHADER_PARAMETER

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaShaders.cpp, строка 84 · prototype

```
FNDIMediaPA16ConvertUB, SHADER_PARAMETER(uint32,OutputWidth)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-461881"></a>

## FNDIMediaShaderPA16toBGRAPS::SetParameters

Plugins/Media/NDIMedia/Source/NDIMediaRendering/Private/NDIMediaShaders.cpp, строка 100 · function

```
void FNDIMediaShaderPA16toBGRAPS::SetParameters(FRHIBatchedShaderParameters & InBatchedParameters,const FParameters & InParameters)
```

AST · строки 100–118

```
102 Объявляет — FNDIMediaPA16ConvertUB UB;
104 Записывает в UB.OutputWidth значение InParameters.OutputSize.X
105 Записывает в UB.OutputHeight значение InParameters.OutputSize.Y
106 Записывает в UB.ColorTransform значение InParameters.ColorTransform
107 Записывает в UB.CSTransform значение InParameters.CSTransform
108 Записывает в UB.EOTF значение static_cast<uint32>(InParameters.Encoding)
109 Записывает в UB.ToneMapMethod значение static_cast<uint32>(InParameters.ToneMapMethod)
110 Записывает в UB.YTexture значение InParameters.YTexture
111 Записывает в UB.UVTexture значение InParameters.UVTexture
112 Записывает в UB.AlphaTexture значение InParameters.AlphaTexture
113 Записывает в UB.SamplerP значение TStaticSamplerState<SF_Point>::GetRHI()
116 Объявляет — TUniformBufferRef<FNDIMediaPA16ConvertUB> Data = TUniformBufferRef<FNDIMediaPA16ConvertUB>::CreateUniformBufferImmediate(UB, UniformBuffer_SingleFrame);
117 Вызывает SetUniformBufferParameter(InBatchedParameters, GetUniformBufferParameter<FNDIMediaPA16ConvertUB>(), Data)
```

<a id="sym-461882"></a>

## NDIlib_v5_load

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.DynamicLoad.h, строка 591 · prototype

```
PROCESSINGNDILIB_API const NDIlib_v5 * NDIlib_v5_load(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461883"></a>

## NDIlib_v4_5_load

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.DynamicLoad.h, строка 594 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const NDIlib_v4_5 * NDIlib_v4_5_load(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461884"></a>

## NDIlib_v4_load

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.DynamicLoad.h, строка 598 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const NDIlib_v4 * NDIlib_v4_load(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461885"></a>

## NDIlib_v3_load

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.DynamicLoad.h, строка 602 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const NDIlib_v3 * NDIlib_v3_load(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461886"></a>

## NDIlib_v2_load

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.DynamicLoad.h, строка 606 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const NDIlib_v2 * NDIlib_v2_load(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461887"></a>

## NDIlib_find_create_t::NDIlib_find_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Find.h, строка 53 · prototype

```
NDIlib_find_create_t::NDIlib_find_create_t(bool show_local_sources_=true,const char * p_groups_=NULL,const char * p_extra_ips_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461916)

<a id="sym-461888"></a>

## NDIlib_find_create_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Find.h, строка 64 · prototype

```
PROCESSINGNDILIB_API NDIlib_find_instance_t NDIlib_find_create_v2(const NDIlib_find_create_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-461889"></a>

## NDIlib_find_destroy

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Find.h, строка 68 · prototype

```
PROCESSINGNDILIB_API void NDIlib_find_destroy(NDIlib_find_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461890"></a>

## NDIlib_find_get_current_sources

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Find.h, строка 75 · prototype

```
PROCESSINGNDILIB_API const NDIlib_source_t * NDIlib_find_get_current_sources(NDIlib_find_instance_t p_instance,uint32_t * p_no_sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-461891"></a>

## NDIlib_find_wait_for_sources

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Find.h, строка 79 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_find_wait_for_sources(NDIlib_find_instance_t p_instance,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461892"></a>

## NDIlib_framesync_create

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 87 · prototype

```
PROCESSINGNDILIB_API NDIlib_framesync_instance_t NDIlib_framesync_create(NDIlib_recv_instance_t p_receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-461893"></a>

## NDIlib_framesync_destroy

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 91 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_destroy(NDIlib_framesync_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461894"></a>

## NDIlib_framesync_capture_audio

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 110 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_capture_audio(NDIlib_framesync_instance_t p_instance,NDIlib_audio_frame_v2_t * p_audio_data,int sample_rate,int no_channels,int no_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-461895"></a>

## NDIlib_framesync_capture_audio_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 116 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_capture_audio_v2(NDIlib_framesync_instance_t p_instance,NDIlib_audio_frame_v3_t * p_audio_data,int sample_rate,int no_channels,int no_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-461896"></a>

## NDIlib_framesync_free_audio

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 124 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_free_audio(NDIlib_framesync_instance_t p_instance,NDIlib_audio_frame_v2_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461897"></a>

## NDIlib_framesync_free_audio_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 128 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_free_audio_v2(NDIlib_framesync_instance_t p_instance,NDIlib_audio_frame_v3_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461898"></a>

## NDIlib_framesync_audio_queue_depth

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 150 · prototype

```
PROCESSINGNDILIB_API int NDIlib_framesync_audio_queue_depth(NDIlib_framesync_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461899"></a>

## NDIlib_framesync_capture_video

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 164 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_capture_video(NDIlib_framesync_instance_t p_instance,NDIlib_video_frame_v2_t * p_video_data,NDIlib_frame_format_type_e field_type NDILIB_CPP_DEFAULT_VALUE (NDIlib_frame_format_type_progressive))
```

Реализация для этой записи пока не установлена.

<a id="sym-461900"></a>

## NDIlib_framesync_free_video

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.FrameSync.h, строка 172 · prototype

```
PROCESSINGNDILIB_API void NDIlib_framesync_free_video(NDIlib_framesync_instance_t p_instance,NDIlib_video_frame_v2_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461901"></a>

## NDIlib_source_t::NDIlib_source_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 40 · function

```
NDIlib_source_t::NDIlib_source_t(const char * p_ndi_name_,const char * p_url_address_)
```

AST · строки 40–41

```
41 Инициализирует — : p_ndi_name(p_ndi_name_), p_url_address(p_url_address_)
41 Пустое тело функции.
```

<a id="sym-461902"></a>

## NDIlib_video_frame_v2_t::NDIlib_video_frame_v2_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 43 · function

```
NDIlib_video_frame_v2_t::NDIlib_video_frame_v2_t(int xres_,int yres_,NDIlib_FourCC_video_type_e FourCC_,int frame_rate_N_,int frame_rate_D_,float picture_aspect_ratio_,NDIlib_frame_format_type_e frame_format_type_,int64_t timecode_,uint8_t * p_data_,int line_stride_in_bytes_,const char * p_metadata_,int64_t timestamp_)
```

AST · строки 43–48

```
46 Инициализирует — : xres(xres_), yres(yres_), FourCC(FourCC_), frame_rate_N(frame_rate_N_), frame_rate_D(frame_rate_D_), picture_aspect_ratio(picture_aspect_ratio_), frame_format_type(frame_format_type_), timecode(timecode_), p_data(p_data_), line_stride_in_bytes(line_stride_in_bytes_), p_metadata(p_metadata_), timestamp(timestamp_)
48 Пустое тело функции.
```

<a id="sym-461903"></a>

## NDIlib_audio_frame_v2_t::NDIlib_audio_frame_v2_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 50 · function

```
NDIlib_audio_frame_v2_t::NDIlib_audio_frame_v2_t(int sample_rate_,int no_channels_,int no_samples_,int64_t timecode_,float * p_data_,int channel_stride_in_bytes_,const char * p_metadata_,int64_t timestamp_)
```

AST · строки 50–53

```
52 Инициализирует — : sample_rate(sample_rate_), no_channels(no_channels_), no_samples(no_samples_), timecode(timecode_), p_data(p_data_), channel_stride_in_bytes(channel_stride_in_bytes_), p_metadata(p_metadata_), timestamp(timestamp_)
53 Пустое тело функции.
```

<a id="sym-461904"></a>

## NDIlib_audio_frame_v3_t::NDIlib_audio_frame_v3_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 55 · function

```
NDIlib_audio_frame_v3_t::NDIlib_audio_frame_v3_t(int sample_rate_,int no_channels_,int no_samples_,int64_t timecode_,NDIlib_FourCC_audio_type_e FourCC_,uint8_t * p_data_,int channel_stride_in_bytes_,const char * p_metadata_,int64_t timestamp_)
```

AST · строки 55–60

```
58 Инициализирует — : sample_rate(sample_rate_), no_channels(no_channels_), no_samples(no_samples_), timecode(timecode_), FourCC(FourCC_), p_data(p_data_), channel_stride_in_bytes(channel_stride_in_bytes_), p_metadata(p_metadata_), timestamp(timestamp_)
60 Пустое тело функции.
```

<a id="sym-461905"></a>

## NDIlib_video_frame_t::NDIlib_video_frame_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 62 · function

```
NDIlib_video_frame_t::NDIlib_video_frame_t(int xres_,int yres_,NDIlib_FourCC_video_type_e FourCC_,int frame_rate_N_,int frame_rate_D_,float picture_aspect_ratio_,NDIlib_frame_format_type_e frame_format_type_,int64_t timecode_,uint8_t * p_data_,int line_stride_in_bytes_)
```

AST · строки 62–67

```
65 Инициализирует — : xres(xres_), yres(yres_), FourCC(FourCC_), frame_rate_N(frame_rate_N_), frame_rate_D(frame_rate_D_), picture_aspect_ratio(picture_aspect_ratio_), frame_format_type(frame_format_type_), timecode(timecode_), p_data(p_data_), line_stride_in_bytes(line_stride_in_bytes_)
67 Пустое тело функции.
```

<a id="sym-461906"></a>

## NDIlib_audio_frame_t::NDIlib_audio_frame_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 69 · function

```
NDIlib_audio_frame_t::NDIlib_audio_frame_t(int sample_rate_,int no_channels_,int no_samples_,int64_t timecode_,float * p_data_,int channel_stride_in_bytes_)
```

AST · строки 69–72

```
71 Инициализирует — : sample_rate(sample_rate_), no_channels(no_channels_), no_samples(no_samples_), timecode(timecode_), p_data(p_data_), channel_stride_in_bytes(channel_stride_in_bytes_)
72 Пустое тело функции.
```

<a id="sym-461907"></a>

## NDIlib_metadata_frame_t::NDIlib_metadata_frame_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 74 · function

```
NDIlib_metadata_frame_t::NDIlib_metadata_frame_t(int length_,int64_t timecode_,char * p_data_)
```

AST · строки 74–75

```
75 Инициализирует — : length(length_), timecode(timecode_), p_data(p_data_)
75 Пустое тело функции.
```

<a id="sym-461908"></a>

## NDIlib_tally_t::NDIlib_tally_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 77 · function

```
NDIlib_tally_t::NDIlib_tally_t(bool on_program_,bool on_preview_)
```

AST · строки 77–78

```
78 Инициализирует — : on_program(on_program_), on_preview(on_preview_)
78 Пустое тело функции.
```

<a id="sym-461909"></a>

## NDIlib_routing_create_t::NDIlib_routing_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 80 · function

```
NDIlib_routing_create_t::NDIlib_routing_create_t(const char * p_ndi_name_,const char * p_groups_)
```

AST · строки 80–81

```
81 Инициализирует — : p_ndi_name(p_ndi_name_), p_groups(p_groups_)
81 Пустое тело функции.
```

<a id="sym-461910"></a>

## NDIlib_recv_create_v3_t::NDIlib_recv_create_v3_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 83 · function

```
NDIlib_recv_create_v3_t::NDIlib_recv_create_v3_t(const NDIlib_source_t source_to_connect_to_,NDIlib_recv_color_format_e color_format_,NDIlib_recv_bandwidth_e bandwidth_,bool allow_video_fields_,const char * p_ndi_name_)
```

AST · строки 83–85

```
85 Инициализирует — : source_to_connect_to(source_to_connect_to_), color_format(color_format_), bandwidth(bandwidth_), allow_video_fields(allow_video_fields_), p_ndi_recv_name(p_ndi_name_)
85 Пустое тело функции.
```

<a id="sym-461911"></a>

## NDIlib_recv_create_t::NDIlib_recv_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 87 · function

```
NDIlib_recv_create_t::NDIlib_recv_create_t(const NDIlib_source_t source_to_connect_to_,NDIlib_recv_color_format_e color_format_,NDIlib_recv_bandwidth_e bandwidth_,bool allow_video_fields_)
```

AST · строки 87–89

```
89 Инициализирует — : source_to_connect_to(source_to_connect_to_), color_format(color_format_), bandwidth(bandwidth_), allow_video_fields(allow_video_fields_)
89 Пустое тело функции.
```

<a id="sym-461912"></a>

## NDIlib_recv_performance_t::NDIlib_recv_performance_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 91 · function

```
NDIlib_recv_performance_t::NDIlib_recv_performance_t(void)
```

AST · строки 91–92

```
92 Инициализирует — : video_frames(0), audio_frames(0), metadata_frames(0)
92 Пустое тело функции.
```

<a id="sym-461913"></a>

## NDIlib_recv_queue_t::NDIlib_recv_queue_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 94 · function

```
NDIlib_recv_queue_t::NDIlib_recv_queue_t(void)
```

AST · строки 94–95

```
95 Инициализирует — : video_frames(0), audio_frames(0), metadata_frames(0)
95 Пустое тело функции.
```

<a id="sym-461914"></a>

## NDIlib_recv_recording_time_t::NDIlib_recv_recording_time_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 97 · function

```
NDIlib_recv_recording_time_t::NDIlib_recv_recording_time_t(void)
```

AST · строки 97–98

```
98 Инициализирует — : no_frames(0), start_time(0), last_time(0)
98 Пустое тело функции.
```

<a id="sym-461915"></a>

## NDIlib_send_create_t::NDIlib_send_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 100 · function

```
NDIlib_send_create_t::NDIlib_send_create_t(const char * p_ndi_name_,const char * p_groups_,bool clock_video_,bool clock_audio_)
```

AST · строки 100–101

```
101 Инициализирует — : p_ndi_name(p_ndi_name_), p_groups(p_groups_), clock_video(clock_video_), clock_audio(clock_audio_)
101 Пустое тело функции.
```

<a id="sym-461916"></a>

## NDIlib_find_create_t::NDIlib_find_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 103 · function

```
NDIlib_find_create_t::NDIlib_find_create_t(bool show_local_sources_,const char * p_groups_,const char * p_extra_ips_)
```

AST · строки 103–104

```
104 Инициализирует — : show_local_sources(show_local_sources_), p_groups(p_groups_), p_extra_ips(p_extra_ips_)
104 Пустое тело функции.
```

<a id="sym-461917"></a>

## NDIlib_audio_frame_interleaved_16s_t::NDIlib_audio_frame_interleaved_16s_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 106 · function

```
NDIlib_audio_frame_interleaved_16s_t::NDIlib_audio_frame_interleaved_16s_t(int sample_rate_,int no_channels_,int no_samples_,int64_t timecode_,int reference_level_,int16_t * p_data_)
```

AST · строки 106–108

```
107 Инициализирует — : sample_rate(sample_rate_), no_channels(no_channels_), no_samples(no_samples_), timecode(timecode_), reference_level(reference_level_), p_data(p_data_)
108 Пустое тело функции.
```

<a id="sym-461918"></a>

## NDIlib_audio_frame_interleaved_32s_t::NDIlib_audio_frame_interleaved_32s_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 110 · function

```
NDIlib_audio_frame_interleaved_32s_t::NDIlib_audio_frame_interleaved_32s_t(int sample_rate_,int no_channels_,int no_samples_,int64_t timecode_,int reference_level_,int32_t * p_data_)
```

AST · строки 110–112

```
111 Инициализирует — : sample_rate(sample_rate_), no_channels(no_channels_), no_samples(no_samples_), timecode(timecode_), reference_level(reference_level_), p_data(p_data_)
112 Пустое тело функции.
```

<a id="sym-461919"></a>

## NDIlib_audio_frame_interleaved_32f_t::NDIlib_audio_frame_interleaved_32f_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.cplusplus.h, строка 114 · function

```
NDIlib_audio_frame_interleaved_32f_t::NDIlib_audio_frame_interleaved_32f_t(int sample_rate_,int no_channels_,int no_samples_,int64_t timecode_,float * p_data_)
```

AST · строки 114–115

```
115 Инициализирует — : sample_rate(sample_rate_), no_channels(no_channels_), no_samples(no_samples_), timecode(timecode_), p_data(p_data_)
115 Пустое тело функции.
```

<a id="sym-461920"></a>

## NDIlib_initialize

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.h, строка 117 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461921"></a>

## NDIlib_destroy

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.h, строка 120 · prototype

```
PROCESSINGNDILIB_API void NDIlib_destroy(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461922"></a>

## NDIlib_version

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.h, строка 123 · prototype

```
PROCESSINGNDILIB_API const char * NDIlib_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461923"></a>

## NDIlib_is_supported_CPU

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Lib.h, строка 127 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_is_supported_CPU(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-461924"></a>

## NDIlib_recv_ptz_is_supported

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 34 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_is_supported(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461925"></a>

## NDIlib_recv_recording_is_supported

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 49 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED bool NDIlib_recv_recording_is_supported(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461926"></a>

## NDIlib_recv_ptz_zoom

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 55 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_zoom(NDIlib_recv_instance_t p_instance,const float zoom_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-461927"></a>

## NDIlib_recv_ptz_zoom_speed

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 60 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_zoom_speed(NDIlib_recv_instance_t p_instance,const float zoom_speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-461928"></a>

## NDIlib_recv_ptz_pan_tilt

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 66 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_pan_tilt(NDIlib_recv_instance_t p_instance,const float pan_value,const float tilt_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-461929"></a>

## NDIlib_recv_ptz_pan_tilt_speed

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 72 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_pan_tilt_speed(NDIlib_recv_instance_t p_instance,const float pan_speed,const float tilt_speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-461930"></a>

## NDIlib_recv_ptz_store_preset

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 77 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_store_preset(NDIlib_recv_instance_t p_instance,const int preset_no)
```

Реализация для этой записи пока не установлена.

<a id="sym-461931"></a>

## NDIlib_recv_ptz_recall_preset

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 83 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_recall_preset(NDIlib_recv_instance_t p_instance,const int preset_no,const float speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-461932"></a>

## NDIlib_recv_ptz_auto_focus

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 87 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_auto_focus(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461933"></a>

## NDIlib_recv_ptz_focus

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 92 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_focus(NDIlib_recv_instance_t p_instance,const float focus_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-461934"></a>

## NDIlib_recv_ptz_focus_speed

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 97 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_focus_speed(NDIlib_recv_instance_t p_instance,const float focus_speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-461935"></a>

## NDIlib_recv_ptz_white_balance_auto

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 101 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_white_balance_auto(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461936"></a>

## NDIlib_recv_ptz_white_balance_indoor

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 105 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_white_balance_indoor(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461937"></a>

## NDIlib_recv_ptz_white_balance_outdoor

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 109 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_white_balance_outdoor(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461938"></a>

## NDIlib_recv_ptz_white_balance_oneshot

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 113 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_white_balance_oneshot(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461939"></a>

## NDIlib_recv_ptz_white_balance_manual

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 119 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_white_balance_manual(NDIlib_recv_instance_t p_instance,const float red,const float blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-461940"></a>

## NDIlib_recv_ptz_exposure_auto

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 123 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_exposure_auto(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461941"></a>

## NDIlib_recv_ptz_exposure_manual

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 128 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_exposure_manual(NDIlib_recv_instance_t p_instance,const float exposure_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-461942"></a>

## NDIlib_recv_ptz_exposure_manual_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 135 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_ptz_exposure_manual_v2(NDIlib_recv_instance_t p_instance,const float iris,const float gain,const float shutter_speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-461943"></a>

## NDIlib_recv_recording_start

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 149 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED bool NDIlib_recv_recording_start(NDIlib_recv_instance_t p_instance,const char * p_filename_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-461944"></a>

## NDIlib_recv_recording_stop

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 155 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED bool NDIlib_recv_recording_stop(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461945"></a>

## NDIlib_recv_recording_set_audio_level

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 164 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED bool NDIlib_recv_recording_set_audio_level(NDIlib_recv_instance_t p_instance,const float level_dB)
```

Реализация для этой записи пока не установлена.

<a id="sym-461946"></a>

## NDIlib_recv_recording_is_recording

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 172 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED bool NDIlib_recv_recording_is_recording(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461947"></a>

## NDIlib_recv_recording_get_filename

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 181 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const char * NDIlib_recv_recording_get_filename(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461948"></a>

## NDIlib_recv_recording_get_error

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 189 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const char * NDIlib_recv_recording_get_error(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461949"></a>

## NDIlib_recv_recording_time_t::NDIlib_recv_recording_time_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 203 · prototype

```
NDIlib_recv_recording_time_t::NDIlib_recv_recording_time_t(void)
```

[Разбор связанной реализации](symbols-0462.md#sym-461914)

<a id="sym-461950"></a>

## NDIlib_recv_recording_get_times

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.ex.h, строка 211 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED bool NDIlib_recv_recording_get_times(NDIlib_recv_instance_t p_instance,NDIlib_recv_recording_time_t * p_times)
```

Реализация для этой записи пока не установлена.

<a id="sym-461951"></a>

## NDIlib_recv_create_v3_t::NDIlib_recv_create_v3_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 129 · prototype

```
NDIlib_recv_create_v3_t::NDIlib_recv_create_v3_t(const NDIlib_source_t source_to_connect_to_=NDIlib_source_t (),NDIlib_recv_color_format_e color_format_=NDIlib_recv_color_format_UYVY_BGRA,NDIlib_recv_bandwidth_e bandwidth_=NDIlib_recv_bandwidth_highest,bool allow_video_fields_=true,const char * p_ndi_name_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461910)

<a id="sym-461952"></a>

## NDIlib_recv_performance_t::NDIlib_recv_performance_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 154 · prototype

```
NDIlib_recv_performance_t::NDIlib_recv_performance_t(void)
```

[Разбор связанной реализации](symbols-0462.md#sym-461912)

<a id="sym-461953"></a>

## NDIlib_recv_queue_t::NDIlib_recv_queue_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 170 · prototype

```
NDIlib_recv_queue_t::NDIlib_recv_queue_t(void)
```

[Разбор связанной реализации](symbols-0462.md#sym-461913)

<a id="sym-461954"></a>

## NDIlib_recv_create_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 178 · prototype

```
PROCESSINGNDILIB_API NDIlib_recv_instance_t NDIlib_recv_create_v3(const NDIlib_recv_create_v3_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-461955"></a>

## NDIlib_recv_destroy

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 182 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_destroy(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461956"></a>

## NDIlib_recv_connect

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 187 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_connect(NDIlib_recv_instance_t p_instance,const NDIlib_source_t * p_src NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-461957"></a>

## NDIlib_recv_capture_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 196 · prototype

```
PROCESSINGNDILIB_API NDIlib_frame_type_e NDIlib_recv_capture_v2(NDIlib_recv_instance_t p_instance,NDIlib_video_frame_v2_t * p_video_data,NDIlib_audio_frame_v2_t * p_audio_data,NDIlib_metadata_frame_t * p_metadata,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461958"></a>

## NDIlib_recv_capture_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 211 · prototype

```
PROCESSINGNDILIB_API NDIlib_frame_type_e NDIlib_recv_capture_v3(NDIlib_recv_instance_t p_instance,NDIlib_video_frame_v2_t * p_video_data,NDIlib_audio_frame_v3_t * p_audio_data,NDIlib_metadata_frame_t * p_metadata,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461959"></a>

## NDIlib_recv_free_video_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 221 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_free_video_v2(NDIlib_recv_instance_t p_instance,const NDIlib_video_frame_v2_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461960"></a>

## NDIlib_recv_free_audio_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 225 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_free_audio_v2(NDIlib_recv_instance_t p_instance,const NDIlib_audio_frame_v2_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461961"></a>

## NDIlib_recv_free_audio_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 229 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_free_audio_v3(NDIlib_recv_instance_t p_instance,const NDIlib_audio_frame_v3_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461962"></a>

## NDIlib_recv_free_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 233 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_free_metadata(NDIlib_recv_instance_t p_instance,const NDIlib_metadata_frame_t * p_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-461963"></a>

## NDIlib_recv_free_string

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 238 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_free_string(NDIlib_recv_instance_t p_instance,const char * p_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-461964"></a>

## NDIlib_recv_send_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 243 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_send_metadata(NDIlib_recv_instance_t p_instance,const NDIlib_metadata_frame_t * p_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-461965"></a>

## NDIlib_recv_set_tally

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 248 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_recv_set_tally(NDIlib_recv_instance_t p_instance,const NDIlib_tally_t * p_tally)
```

Реализация для этой записи пока не установлена.

<a id="sym-461966"></a>

## NDIlib_recv_get_performance

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 255 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_get_performance(NDIlib_recv_instance_t p_instance,NDIlib_recv_performance_t * p_total,NDIlib_recv_performance_t * p_dropped)
```

Реализация для этой записи пока не установлена.

<a id="sym-461967"></a>

## NDIlib_recv_get_queue

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 262 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_get_queue(NDIlib_recv_instance_t p_instance,NDIlib_recv_queue_t * p_total)
```

Реализация для этой записи пока не установлена.

<a id="sym-461968"></a>

## NDIlib_recv_clear_connection_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 268 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_clear_connection_metadata(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461969"></a>

## NDIlib_recv_add_connection_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 273 · prototype

```
PROCESSINGNDILIB_API void NDIlib_recv_add_connection_metadata(NDIlib_recv_instance_t p_instance,const NDIlib_metadata_frame_t * p_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-461970"></a>

## NDIlib_recv_get_no_connections

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 278 · prototype

```
PROCESSINGNDILIB_API int NDIlib_recv_get_no_connections(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461971"></a>

## NDIlib_recv_get_web_control

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Recv.h, строка 287 · prototype

```
PROCESSINGNDILIB_API const char * NDIlib_recv_get_web_control(NDIlib_recv_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461972"></a>

## NDIlib_routing_create_t::NDIlib_routing_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 45 · prototype

```
NDIlib_routing_create_t::NDIlib_routing_create_t(const char * p_ndi_name_=NULL,const char * p_groups_=NULL)
```

[Разбор связанной реализации](symbols-0462.md#sym-461909)

<a id="sym-461973"></a>

## NDIlib_routing_create

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 51 · prototype

```
PROCESSINGNDILIB_API NDIlib_routing_instance_t NDIlib_routing_create(const NDIlib_routing_create_t * p_create_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-461974"></a>

## NDIlib_routing_destroy

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 55 · prototype

```
PROCESSINGNDILIB_API void NDIlib_routing_destroy(NDIlib_routing_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461975"></a>

## NDIlib_routing_change

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 59 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_routing_change(NDIlib_routing_instance_t p_instance,const NDIlib_source_t * p_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-461976"></a>

## NDIlib_routing_clear

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 63 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_routing_clear(NDIlib_routing_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461977"></a>

## NDIlib_routing_get_no_connections

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 70 · prototype

```
PROCESSINGNDILIB_API int NDIlib_routing_get_no_connections(NDIlib_routing_instance_t p_instance,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461978"></a>

## NDIlib_routing_get_source_name

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Routing.h, строка 75 · prototype

```
PROCESSINGNDILIB_API const NDIlib_source_t * NDIlib_routing_get_source_name(NDIlib_routing_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461979"></a>

## NDIlib_send_create_t::NDIlib_send_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 51 · prototype

```
NDIlib_send_create_t::NDIlib_send_create_t(const char * p_ndi_name_=NULL,const char * p_groups_=NULL,bool clock_video_=true,bool clock_audio_=true)
```

[Разбор связанной реализации](symbols-0462.md#sym-461915)

<a id="sym-461980"></a>

## NDIlib_send_create

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 62 · prototype

```
PROCESSINGNDILIB_API NDIlib_send_instance_t NDIlib_send_create(const NDIlib_send_create_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-461981"></a>

## NDIlib_send_destroy

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 66 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_destroy(NDIlib_send_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461982"></a>

## NDIlib_send_send_video_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 70 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_send_video_v2(NDIlib_send_instance_t p_instance,const NDIlib_video_frame_v2_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461983"></a>

## NDIlib_send_send_video_async_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 87 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_send_video_async_v2(NDIlib_send_instance_t p_instance,const NDIlib_video_frame_v2_t * p_video_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461984"></a>

## NDIlib_send_send_audio_v2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 91 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_send_audio_v2(NDIlib_send_instance_t p_instance,const NDIlib_audio_frame_v2_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461985"></a>

## NDIlib_send_send_audio_v3

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 95 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_send_audio_v3(NDIlib_send_instance_t p_instance,const NDIlib_audio_frame_v3_t * p_audio_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-461986"></a>

## NDIlib_send_send_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 99 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_send_metadata(NDIlib_send_instance_t p_instance,const NDIlib_metadata_frame_t * p_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-461987"></a>

## NDIlib_send_capture

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 103 · prototype

```
PROCESSINGNDILIB_API NDIlib_frame_type_e NDIlib_send_capture(NDIlib_send_instance_t p_instance,NDIlib_metadata_frame_t * p_metadata,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461988"></a>

## NDIlib_send_free_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 111 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_free_metadata(NDIlib_send_instance_t p_instance,const NDIlib_metadata_frame_t * p_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-461989"></a>

## NDIlib_send_get_tally

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 117 · prototype

```
PROCESSINGNDILIB_API bool NDIlib_send_get_tally(NDIlib_send_instance_t p_instance,NDIlib_tally_t * p_tally,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461990"></a>

## NDIlib_send_get_no_connections

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 124 · prototype

```
PROCESSINGNDILIB_API int NDIlib_send_get_no_connections(NDIlib_send_instance_t p_instance,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-461991"></a>

## NDIlib_send_clear_connection_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 130 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_clear_connection_metadata(NDIlib_send_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461992"></a>

## NDIlib_send_add_connection_metadata

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 135 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_add_connection_metadata(NDIlib_send_instance_t p_instance,const NDIlib_metadata_frame_t * p_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-461993"></a>

## NDIlib_send_set_failover

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 141 · prototype

```
PROCESSINGNDILIB_API void NDIlib_send_set_failover(NDIlib_send_instance_t p_instance,const NDIlib_source_t * p_failover_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-461994"></a>

## NDIlib_send_get_source_name

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.Send.h, строка 145 · prototype

```
PROCESSINGNDILIB_API const NDIlib_source_t * NDIlib_send_get_source_name(NDIlib_send_instance_t p_instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-461995"></a>

## NDIlib_video_frame_t::NDIlib_video_frame_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 60 · prototype

```
NDIlib_video_frame_t::NDIlib_video_frame_t(int xres_=0,int yres_=0,NDIlib_FourCC_video_type_e FourCC_=NDIlib_FourCC_type_UYVY,int frame_rate_N_=30000,int frame_rate_D_=1001,float picture_aspect_ratio_=0.0f,NDIlib_frame_format_type_e frame_format_type_=NDIlib_frame_format_type_progressive,int64_t timecode_=NDIlib_send_timecode_synthesize,uint8_t * p_data_=NULL,int line_stride_in_bytes_=0)
```

[Разбор связанной реализации](symbols-0462.md#sym-461905)

<a id="sym-461996"></a>

## NDIlib_audio_frame_t::NDIlib_audio_frame_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 94 · prototype

```
NDIlib_audio_frame_t::NDIlib_audio_frame_t(int sample_rate_=48000,int no_channels_=2,int no_samples_=0,int64_t timecode_=NDIlib_send_timecode_synthesize,float * p_data_=NULL,int channel_stride_in_bytes_=0)
```

[Разбор связанной реализации](symbols-0462.md#sym-461906)

<a id="sym-461997"></a>

## NDIlib_find_create2

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 104 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED NDIlib_find_instance_t NDIlib_find_create2(const NDIlib_find_create_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-461998"></a>

## NDIlib_find_create

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 107 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED NDIlib_find_instance_t NDIlib_find_create(const NDIlib_find_create_t * p_create_settings NDILIB_CPP_DEFAULT_VALUE (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-461999"></a>

## NDIlib_find_get_sources

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 114 · prototype

```
PROCESSINGNDILIB_API PROCESSINGNDILIB_DEPRECATED const NDIlib_source_t * NDIlib_find_get_sources(NDIlib_find_instance_t p_instance,uint32_t * p_no_sources,uint32_t timeout_in_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-462000"></a>

## NDIlib_recv_create_t::NDIlib_recv_create_t

Plugins/Media/NDIMedia/Source/ThirdParty/NDI/Include/Processing.NDI.deprecated.h, строка 137 · prototype

```
NDIlib_recv_create_t::NDIlib_recv_create_t(const NDIlib_source_t source_to_connect_to_=NDIlib_source_t (),NDIlib_recv_color_format_e color_format_=NDIlib_recv_color_format_UYVY_BGRA,NDIlib_recv_bandwidth_e bandwidth_=NDIlib_recv_bandwidth_highest,bool allow_video_fields_=true)
```

[Разбор связанной реализации](symbols-0462.md#sym-461911)

