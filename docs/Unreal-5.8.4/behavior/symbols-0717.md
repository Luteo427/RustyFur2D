# Записи 716001–717000

[По модулям](README.md) · [Предыдущий том](symbols-0716.md) · [Следующий том](symbols-0718.md)

<a id="sym-716001"></a>

## cv::rgbd::Odometry::prepareFrameCache

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 599 · prototype

```
CV_WRAP Size cv::rgbd::Odometry::prepareFrameCache(Ptr<OdometryFrame> & frame,int cacheType) const
```

Комментарий исходника

```
Prepare a cache for the frame. The function checks the precomputed/passed data (throws the error if this data
does not satisfy) and computes all remaining cache data needed for the frame. Returned size is a resolution
of the prepared frame.
@param frame The odometry which will process the frame.
@param cacheType The cache type: CACHE_SRC, CACHE_DST or CACHE_ALL.
```

<a id="sym-716002"></a>

## cv::rgbd::Odometry::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 601 · prototype

```
CV_WRAP Ptr<Odometry> cv::rgbd::Odometry::create(const String & odometryType)
```

Реализация для этой записи пока не установлена.

<a id="sym-716003"></a>

## cv::rgbd::Odometry::getCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 604 · prototype

```
CV_WRAP cv::Mat cv::rgbd::Odometry::getCameraMatrix() const
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716004"></a>

## cv::rgbd::Odometry::setCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 606 · prototype

```
CV_WRAP void cv::rgbd::Odometry::setCameraMatrix(const cv::Mat & val)
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716005"></a>

## cv::rgbd::Odometry::getTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 608 · prototype

```
CV_WRAP int cv::rgbd::Odometry::getTransformType() const
```

Явное объявление · строки 608–608

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716006"></a>

## cv::rgbd::Odometry::setTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 610 · prototype

```
CV_WRAP void cv::rgbd::Odometry::setTransformType(int val)
```

Явное объявление · строки 610–610

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716007"></a>

## cv::rgbd::Odometry::checkParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 614 · prototype

```
void cv::rgbd::Odometry::checkParams() const
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716008"></a>

## cv::rgbd::Odometry::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 617 · prototype

```
bool cv::rgbd::Odometry::computeImpl(const Ptr<OdometryFrame> & srcFrame,const Ptr<OdometryFrame> & dstFrame,OutputArray Rt,const Mat & initRt) const
```

Явное объявление · строки 617–617

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716009"></a>

## cv::rgbd::RgbdOdometry::RgbdOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 627 · prototype

```
cv::rgbd::RgbdOdometry::RgbdOdometry()
```

Вхождение вызова · строки 627–627

```
627 В теле другой функции вызывается RgbdOdometry(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716010"></a>

## cv::rgbd::RgbdOdometry::RgbdOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 640 · prototype

```
cv::rgbd::RgbdOdometry::RgbdOdometry(const Mat & cameraMatrix,float minDepth=Odometry::DEFAULT_MIN_DEPTH (),float maxDepth=Odometry::DEFAULT_MAX_DEPTH (),float maxDepthDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),const std::vector<int> & iterCounts=std::vector<int> (),const std::vector<float> & minGradientMagnitudes=std::vector<float> (),float maxPointsPart=Odometry::DEFAULT_MAX_POINTS_PART (),int transformType=Odometry::RIGID_BODY_MOTION)
```

Комментарий исходника

```
Constructor.
@param cameraMatrix Camera matrix
@param minDepth Pixels with depth less than minDepth will not be used (in meters)
@param maxDepth Pixels with depth larger than maxDepth will not be used (in meters)
@param maxDepthDiff Correspondences between pixels of two given frames will be filtered out
                    if their depth difference is larger than maxDepthDiff (in meters)
@param iterCounts Count of iterations on each pyramid level.
@param minGradientMagnitudes For each pyramid level the pixels will be filtered out
                             if they have gradient magnitude less than minGradientMagnitudes[level].
@param maxPointsPart The method uses a random pixels subset of size frameWidth x frameHeight x pointsPart
@param transformType Class of transformation
```

<a id="sym-716011"></a>

## cv::rgbd::RgbdOdometry::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 645 · prototype

```
CV_WRAP Ptr<RgbdOdometry> cv::rgbd::RgbdOdometry::create(const Mat & cameraMatrix=Mat (),float minDepth=Odometry::DEFAULT_MIN_DEPTH (),float maxDepth=Odometry::DEFAULT_MAX_DEPTH (),float maxDepthDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),const std::vector<int> & iterCounts=std::vector<int> (),const std::vector<float> & minGradientMagnitudes=std::vector<float> (),float maxPointsPart=Odometry::DEFAULT_MAX_POINTS_PART (),int transformType=Odometry::RIGID_BODY_MOTION)
```

Реализация для этой записи пока не установлена.

<a id="sym-716012"></a>

## cv::rgbd::RgbdOdometry::prepareFrameCache

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 650 · prototype

```
CV_WRAP Size cv::rgbd::RgbdOdometry::prepareFrameCache(Ptr<OdometryFrame> & frame,int cacheType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716013"></a>

## cv::rgbd::RgbdOdometry::getCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 652 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdOdometry::getCameraMatrix() const
```

Границы Ctags · строки 652–655

```
654 Возвращает cameraMatrix
```

<a id="sym-716014"></a>

## cv::rgbd::RgbdOdometry::setCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 656 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setCameraMatrix(const cv::Mat & val)
```

Выполняет присваивание cameraMatrix из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 656–659

```
658 Записывает в cameraMatrix значение val
```

<a id="sym-716015"></a>

## cv::rgbd::RgbdOdometry::getMinDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 660 · function

```
CV_WRAP double cv::rgbd::RgbdOdometry::getMinDepth() const
```

AST · строки 660–663

```
662 Возвращает minDepth
```

<a id="sym-716016"></a>

## cv::rgbd::RgbdOdometry::setMinDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 664 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMinDepth(double val)
```

Выполняет присваивание minDepth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 664–667

```
666 Записывает в minDepth значение val
```

<a id="sym-716017"></a>

## cv::rgbd::RgbdOdometry::getMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 668 · function

```
CV_WRAP double cv::rgbd::RgbdOdometry::getMaxDepth() const
```

AST · строки 668–671

```
670 Возвращает maxDepth
```

<a id="sym-716018"></a>

## cv::rgbd::RgbdOdometry::setMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 672 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMaxDepth(double val)
```

Выполняет присваивание maxDepth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 672–675

```
674 Записывает в maxDepth значение val
```

<a id="sym-716019"></a>

## cv::rgbd::RgbdOdometry::getMaxDepthDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 676 · function

```
CV_WRAP double cv::rgbd::RgbdOdometry::getMaxDepthDiff() const
```

AST · строки 676–679

```
678 Возвращает maxDepthDiff
```

<a id="sym-716020"></a>

## cv::rgbd::RgbdOdometry::setMaxDepthDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 680 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMaxDepthDiff(double val)
```

Выполняет присваивание maxDepthDiff из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 680–683

```
682 Записывает в maxDepthDiff значение val
```

<a id="sym-716021"></a>

## cv::rgbd::RgbdOdometry::getIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 684 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdOdometry::getIterationCounts() const
```

AST · строки 684–687

```
686 Возвращает iterCounts
```

<a id="sym-716022"></a>

## cv::rgbd::RgbdOdometry::setIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 688 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setIterationCounts(const cv::Mat & val)
```

Выполняет присваивание iterCounts из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 688–691

```
690 Записывает в iterCounts значение val
```

<a id="sym-716023"></a>

## cv::rgbd::RgbdOdometry::getMinGradientMagnitudes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 692 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdOdometry::getMinGradientMagnitudes() const
```

AST · строки 692–695

```
694 Возвращает minGradientMagnitudes
```

<a id="sym-716024"></a>

## cv::rgbd::RgbdOdometry::setMinGradientMagnitudes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 696 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMinGradientMagnitudes(const cv::Mat & val)
```

Выполняет присваивание minGradientMagnitudes из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 696–699

```
698 Записывает в minGradientMagnitudes значение val
```

<a id="sym-716025"></a>

## cv::rgbd::RgbdOdometry::getMaxPointsPart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 700 · function

```
CV_WRAP double cv::rgbd::RgbdOdometry::getMaxPointsPart() const
```

AST · строки 700–703

```
702 Возвращает maxPointsPart
```

<a id="sym-716026"></a>

## cv::rgbd::RgbdOdometry::setMaxPointsPart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 704 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMaxPointsPart(double val)
```

Выполняет присваивание maxPointsPart из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 704–707

```
706 Записывает в maxPointsPart значение val
```

<a id="sym-716027"></a>

## cv::rgbd::RgbdOdometry::getTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 708 · function

```
CV_WRAP int cv::rgbd::RgbdOdometry::getTransformType() const
```

Границы Ctags · строки 708–711

```
710 Возвращает transformType
```

<a id="sym-716028"></a>

## cv::rgbd::RgbdOdometry::setTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 712 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setTransformType(int val)
```

Выполняет присваивание transformType из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 712–715

```
714 Записывает в transformType значение val
```

<a id="sym-716029"></a>

## cv::rgbd::RgbdOdometry::getMaxTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 716 · function

```
CV_WRAP double cv::rgbd::RgbdOdometry::getMaxTranslation() const
```

AST · строки 716–719

```
718 Возвращает maxTranslation
```

<a id="sym-716030"></a>

## cv::rgbd::RgbdOdometry::setMaxTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 720 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMaxTranslation(double val)
```

Выполняет присваивание maxTranslation из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 720–723

```
722 Записывает в maxTranslation значение val
```

<a id="sym-716031"></a>

## cv::rgbd::RgbdOdometry::getMaxRotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 724 · function

```
CV_WRAP double cv::rgbd::RgbdOdometry::getMaxRotation() const
```

AST · строки 724–727

```
726 Возвращает maxRotation
```

<a id="sym-716032"></a>

## cv::rgbd::RgbdOdometry::setMaxRotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 728 · function

```
CV_WRAP void cv::rgbd::RgbdOdometry::setMaxRotation(double val)
```

Выполняет присваивание maxRotation из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 728–731

```
730 Записывает в maxRotation значение val
```

<a id="sym-716033"></a>

## cv::rgbd::RgbdOdometry::checkParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 735 · prototype

```
void cv::rgbd::RgbdOdometry::checkParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716034"></a>

## cv::rgbd::RgbdOdometry::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 738 · prototype

```
bool cv::rgbd::RgbdOdometry::computeImpl(const Ptr<OdometryFrame> & srcFrame,const Ptr<OdometryFrame> & dstFrame,OutputArray Rt,const Mat & initRt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716035"></a>

## cv::rgbd::ICPOdometry::ICPOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 762 · prototype

```
cv::rgbd::ICPOdometry::ICPOdometry()
```

Вхождение вызова · строки 762–762

```
762 В теле другой функции вызывается ICPOdometry(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716036"></a>

## cv::rgbd::ICPOdometry::ICPOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 773 · prototype

```
cv::rgbd::ICPOdometry::ICPOdometry(const Mat & cameraMatrix,float minDepth=Odometry::DEFAULT_MIN_DEPTH (),float maxDepth=Odometry::DEFAULT_MAX_DEPTH (),float maxDepthDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),float maxPointsPart=Odometry::DEFAULT_MAX_POINTS_PART (),const std::vector<int> & iterCounts=std::vector<int> (),int transformType=Odometry::RIGID_BODY_MOTION)
```

Комментарий исходника

```
Constructor.
@param cameraMatrix Camera matrix
@param minDepth Pixels with depth less than minDepth will not be used
@param maxDepth Pixels with depth larger than maxDepth will not be used
@param maxDepthDiff Correspondences between pixels of two given frames will be filtered out
                    if their depth difference is larger than maxDepthDiff
@param maxPointsPart The method uses a random pixels subset of size frameWidth x frameHeight x pointsPart
@param iterCounts Count of iterations on each pyramid level.
@param transformType Class of trasformation
```

<a id="sym-716037"></a>

## cv::rgbd::ICPOdometry::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 777 · prototype

```
CV_WRAP Ptr<ICPOdometry> cv::rgbd::ICPOdometry::create(const Mat & cameraMatrix=Mat (),float minDepth=Odometry::DEFAULT_MIN_DEPTH (),float maxDepth=Odometry::DEFAULT_MAX_DEPTH (),float maxDepthDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),float maxPointsPart=Odometry::DEFAULT_MAX_POINTS_PART (),const std::vector<int> & iterCounts=std::vector<int> (),int transformType=Odometry::RIGID_BODY_MOTION)
```

Реализация для этой записи пока не установлена.

<a id="sym-716038"></a>

## cv::rgbd::ICPOdometry::prepareFrameCache

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 781 · prototype

```
CV_WRAP Size cv::rgbd::ICPOdometry::prepareFrameCache(Ptr<OdometryFrame> & frame,int cacheType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716039"></a>

## cv::rgbd::ICPOdometry::getCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 783 · function

```
CV_WRAP cv::Mat cv::rgbd::ICPOdometry::getCameraMatrix() const
```

Границы Ctags · строки 783–786

```
785 Возвращает cameraMatrix
```

<a id="sym-716040"></a>

## cv::rgbd::ICPOdometry::setCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 787 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setCameraMatrix(const cv::Mat & val)
```

Выполняет присваивание cameraMatrix из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 787–790

```
789 Записывает в cameraMatrix значение val
```

<a id="sym-716041"></a>

## cv::rgbd::ICPOdometry::getMinDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 791 · function

```
CV_WRAP double cv::rgbd::ICPOdometry::getMinDepth() const
```

AST · строки 791–794

```
793 Возвращает minDepth
```

<a id="sym-716042"></a>

## cv::rgbd::ICPOdometry::setMinDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 795 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setMinDepth(double val)
```

Выполняет присваивание minDepth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 795–798

```
797 Записывает в minDepth значение val
```

<a id="sym-716043"></a>

## cv::rgbd::ICPOdometry::getMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 799 · function

```
CV_WRAP double cv::rgbd::ICPOdometry::getMaxDepth() const
```

AST · строки 799–802

```
801 Возвращает maxDepth
```

<a id="sym-716044"></a>

## cv::rgbd::ICPOdometry::setMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 803 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setMaxDepth(double val)
```

Выполняет присваивание maxDepth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 803–806

```
805 Записывает в maxDepth значение val
```

<a id="sym-716045"></a>

## cv::rgbd::ICPOdometry::getMaxDepthDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 807 · function

```
CV_WRAP double cv::rgbd::ICPOdometry::getMaxDepthDiff() const
```

AST · строки 807–810

```
809 Возвращает maxDepthDiff
```

<a id="sym-716046"></a>

## cv::rgbd::ICPOdometry::setMaxDepthDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 811 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setMaxDepthDiff(double val)
```

Выполняет присваивание maxDepthDiff из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 811–814

```
813 Записывает в maxDepthDiff значение val
```

<a id="sym-716047"></a>

## cv::rgbd::ICPOdometry::getIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 815 · function

```
CV_WRAP cv::Mat cv::rgbd::ICPOdometry::getIterationCounts() const
```

AST · строки 815–818

```
817 Возвращает iterCounts
```

<a id="sym-716048"></a>

## cv::rgbd::ICPOdometry::setIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 819 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setIterationCounts(const cv::Mat & val)
```

Выполняет присваивание iterCounts из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 819–822

```
821 Записывает в iterCounts значение val
```

<a id="sym-716049"></a>

## cv::rgbd::ICPOdometry::getMaxPointsPart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 823 · function

```
CV_WRAP double cv::rgbd::ICPOdometry::getMaxPointsPart() const
```

AST · строки 823–826

```
825 Возвращает maxPointsPart
```

<a id="sym-716050"></a>

## cv::rgbd::ICPOdometry::setMaxPointsPart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 827 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setMaxPointsPart(double val)
```

Выполняет присваивание maxPointsPart из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 827–830

```
829 Записывает в maxPointsPart значение val
```

<a id="sym-716051"></a>

## cv::rgbd::ICPOdometry::getTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 831 · function

```
CV_WRAP int cv::rgbd::ICPOdometry::getTransformType() const
```

Границы Ctags · строки 831–834

```
833 Возвращает transformType
```

<a id="sym-716052"></a>

## cv::rgbd::ICPOdometry::setTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 835 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setTransformType(int val)
```

Выполняет присваивание transformType из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 835–838

```
837 Записывает в transformType значение val
```

<a id="sym-716053"></a>

## cv::rgbd::ICPOdometry::getMaxTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 839 · function

```
CV_WRAP double cv::rgbd::ICPOdometry::getMaxTranslation() const
```

AST · строки 839–842

```
841 Возвращает maxTranslation
```

<a id="sym-716054"></a>

## cv::rgbd::ICPOdometry::setMaxTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 843 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setMaxTranslation(double val)
```

Выполняет присваивание maxTranslation из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 843–846

```
845 Записывает в maxTranslation значение val
```

<a id="sym-716055"></a>

## cv::rgbd::ICPOdometry::getMaxRotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 847 · function

```
CV_WRAP double cv::rgbd::ICPOdometry::getMaxRotation() const
```

AST · строки 847–850

```
849 Возвращает maxRotation
```

<a id="sym-716056"></a>

## cv::rgbd::ICPOdometry::setMaxRotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 851 · function

```
CV_WRAP void cv::rgbd::ICPOdometry::setMaxRotation(double val)
```

Выполняет присваивание maxRotation из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 851–854

```
853 Записывает в maxRotation значение val
```

<a id="sym-716057"></a>

## cv::rgbd::ICPOdometry::getNormalsComputer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 855 · function

```
CV_WRAP Ptr<RgbdNormals> cv::rgbd::ICPOdometry::getNormalsComputer() const
```

AST · строки 855–858

```
857 Возвращает normalsComputer
```

<a id="sym-716058"></a>

## cv::rgbd::ICPOdometry::checkParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 862 · prototype

```
void cv::rgbd::ICPOdometry::checkParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716059"></a>

## cv::rgbd::ICPOdometry::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 865 · prototype

```
bool cv::rgbd::ICPOdometry::computeImpl(const Ptr<OdometryFrame> & srcFrame,const Ptr<OdometryFrame> & dstFrame,OutputArray Rt,const Mat & initRt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716060"></a>

## cv::rgbd::RgbdICPOdometry::RgbdICPOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 890 · prototype

```
cv::rgbd::RgbdICPOdometry::RgbdICPOdometry()
```

Вхождение вызова · строки 890–890

```
890 В теле другой функции вызывается RgbdICPOdometry(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716061"></a>

## cv::rgbd::RgbdICPOdometry::RgbdICPOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 903 · prototype

```
cv::rgbd::RgbdICPOdometry::RgbdICPOdometry(const Mat & cameraMatrix,float minDepth=Odometry::DEFAULT_MIN_DEPTH (),float maxDepth=Odometry::DEFAULT_MAX_DEPTH (),float maxDepthDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),float maxPointsPart=Odometry::DEFAULT_MAX_POINTS_PART (),const std::vector<int> & iterCounts=std::vector<int> (),const std::vector<float> & minGradientMagnitudes=std::vector<float> (),int transformType=Odometry::RIGID_BODY_MOTION)
```

Комментарий исходника

```
Constructor.
@param cameraMatrix Camera matrix
@param minDepth Pixels with depth less than minDepth will not be used
@param maxDepth Pixels with depth larger than maxDepth will not be used
@param maxDepthDiff Correspondences between pixels of two given frames will be filtered out
                    if their depth difference is larger than maxDepthDiff
@param maxPointsPart The method uses a random pixels subset of size frameWidth x frameHeight x pointsPart
@param iterCounts Count of iterations on each pyramid level.
@param minGradientMagnitudes For each pyramid level the pixels will be filtered out
                             if they have gradient magnitude less than minGradientMagnitudes[level].
@param transformType Class of trasformation
```

<a id="sym-716062"></a>

## cv::rgbd::RgbdICPOdometry::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 909 · prototype

```
CV_WRAP Ptr<RgbdICPOdometry> cv::rgbd::RgbdICPOdometry::create(const Mat & cameraMatrix=Mat (),float minDepth=Odometry::DEFAULT_MIN_DEPTH (),float maxDepth=Odometry::DEFAULT_MAX_DEPTH (),float maxDepthDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),float maxPointsPart=Odometry::DEFAULT_MAX_POINTS_PART (),const std::vector<int> & iterCounts=std::vector<int> (),const std::vector<float> & minGradientMagnitudes=std::vector<float> (),int transformType=Odometry::RIGID_BODY_MOTION)
```

Реализация для этой записи пока не установлена.

<a id="sym-716063"></a>

## cv::rgbd::RgbdICPOdometry::prepareFrameCache

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 915 · prototype

```
CV_WRAP Size cv::rgbd::RgbdICPOdometry::prepareFrameCache(Ptr<OdometryFrame> & frame,int cacheType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716064"></a>

## cv::rgbd::RgbdICPOdometry::getCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 917 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdICPOdometry::getCameraMatrix() const
```

Границы Ctags · строки 917–920

```
919 Возвращает cameraMatrix
```

<a id="sym-716065"></a>

## cv::rgbd::RgbdICPOdometry::setCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 921 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setCameraMatrix(const cv::Mat & val)
```

Выполняет присваивание cameraMatrix из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 921–924

```
923 Записывает в cameraMatrix значение val
```

<a id="sym-716066"></a>

## cv::rgbd::RgbdICPOdometry::getMinDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 925 · function

```
CV_WRAP double cv::rgbd::RgbdICPOdometry::getMinDepth() const
```

AST · строки 925–928

```
927 Возвращает minDepth
```

<a id="sym-716067"></a>

## cv::rgbd::RgbdICPOdometry::setMinDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 929 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMinDepth(double val)
```

Выполняет присваивание minDepth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 929–932

```
931 Записывает в minDepth значение val
```

<a id="sym-716068"></a>

## cv::rgbd::RgbdICPOdometry::getMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 933 · function

```
CV_WRAP double cv::rgbd::RgbdICPOdometry::getMaxDepth() const
```

AST · строки 933–936

```
935 Возвращает maxDepth
```

<a id="sym-716069"></a>

## cv::rgbd::RgbdICPOdometry::setMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 937 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMaxDepth(double val)
```

Выполняет присваивание maxDepth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 937–940

```
939 Записывает в maxDepth значение val
```

<a id="sym-716070"></a>

## cv::rgbd::RgbdICPOdometry::getMaxDepthDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 941 · function

```
CV_WRAP double cv::rgbd::RgbdICPOdometry::getMaxDepthDiff() const
```

AST · строки 941–944

```
943 Возвращает maxDepthDiff
```

<a id="sym-716071"></a>

## cv::rgbd::RgbdICPOdometry::setMaxDepthDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 945 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMaxDepthDiff(double val)
```

Выполняет присваивание maxDepthDiff из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 945–948

```
947 Записывает в maxDepthDiff значение val
```

<a id="sym-716072"></a>

## cv::rgbd::RgbdICPOdometry::getMaxPointsPart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 949 · function

```
CV_WRAP double cv::rgbd::RgbdICPOdometry::getMaxPointsPart() const
```

AST · строки 949–952

```
951 Возвращает maxPointsPart
```

<a id="sym-716073"></a>

## cv::rgbd::RgbdICPOdometry::setMaxPointsPart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 953 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMaxPointsPart(double val)
```

Выполняет присваивание maxPointsPart из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 953–956

```
955 Записывает в maxPointsPart значение val
```

<a id="sym-716074"></a>

## cv::rgbd::RgbdICPOdometry::getIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 957 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdICPOdometry::getIterationCounts() const
```

AST · строки 957–960

```
959 Возвращает iterCounts
```

<a id="sym-716075"></a>

## cv::rgbd::RgbdICPOdometry::setIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 961 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setIterationCounts(const cv::Mat & val)
```

Выполняет присваивание iterCounts из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 961–964

```
963 Записывает в iterCounts значение val
```

<a id="sym-716076"></a>

## cv::rgbd::RgbdICPOdometry::getMinGradientMagnitudes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 965 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdICPOdometry::getMinGradientMagnitudes() const
```

AST · строки 965–968

```
967 Возвращает minGradientMagnitudes
```

<a id="sym-716077"></a>

## cv::rgbd::RgbdICPOdometry::setMinGradientMagnitudes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 969 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMinGradientMagnitudes(const cv::Mat & val)
```

Выполняет присваивание minGradientMagnitudes из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 969–972

```
971 Записывает в minGradientMagnitudes значение val
```

<a id="sym-716078"></a>

## cv::rgbd::RgbdICPOdometry::getTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 973 · function

```
CV_WRAP int cv::rgbd::RgbdICPOdometry::getTransformType() const
```

Границы Ctags · строки 973–976

```
975 Возвращает transformType
```

<a id="sym-716079"></a>

## cv::rgbd::RgbdICPOdometry::setTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 977 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setTransformType(int val)
```

Выполняет присваивание transformType из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 977–980

```
979 Записывает в transformType значение val
```

<a id="sym-716080"></a>

## cv::rgbd::RgbdICPOdometry::getMaxTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 981 · function

```
CV_WRAP double cv::rgbd::RgbdICPOdometry::getMaxTranslation() const
```

AST · строки 981–984

```
983 Возвращает maxTranslation
```

<a id="sym-716081"></a>

## cv::rgbd::RgbdICPOdometry::setMaxTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 985 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMaxTranslation(double val)
```

Выполняет присваивание maxTranslation из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 985–988

```
987 Записывает в maxTranslation значение val
```

<a id="sym-716082"></a>

## cv::rgbd::RgbdICPOdometry::getMaxRotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 989 · function

```
CV_WRAP double cv::rgbd::RgbdICPOdometry::getMaxRotation() const
```

AST · строки 989–992

```
991 Возвращает maxRotation
```

<a id="sym-716083"></a>

## cv::rgbd::RgbdICPOdometry::setMaxRotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 993 · function

```
CV_WRAP void cv::rgbd::RgbdICPOdometry::setMaxRotation(double val)
```

Выполняет присваивание maxRotation из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 993–996

```
995 Записывает в maxRotation значение val
```

<a id="sym-716084"></a>

## cv::rgbd::RgbdICPOdometry::getNormalsComputer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 997 · function

```
CV_WRAP Ptr<RgbdNormals> cv::rgbd::RgbdICPOdometry::getNormalsComputer() const
```

AST · строки 997–1000

```
999 Возвращает normalsComputer
```

<a id="sym-716085"></a>

## cv::rgbd::RgbdICPOdometry::checkParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1004 · prototype

```
void cv::rgbd::RgbdICPOdometry::checkParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716086"></a>

## cv::rgbd::RgbdICPOdometry::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1007 · prototype

```
bool cv::rgbd::RgbdICPOdometry::computeImpl(const Ptr<OdometryFrame> & srcFrame,const Ptr<OdometryFrame> & dstFrame,OutputArray Rt,const Mat & initRt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716087"></a>

## cv::rgbd::FastICPOdometry::FastICPOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1042 · prototype

```
cv::rgbd::FastICPOdometry::FastICPOdometry()
```

Вхождение вызова · строки 1042–1042

```
1042 В теле другой функции вызывается FastICPOdometry(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716088"></a>

## cv::rgbd::FastICPOdometry::FastICPOdometry

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1054 · prototype

```
cv::rgbd::FastICPOdometry::FastICPOdometry(const Mat & cameraMatrix,float maxDistDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),float angleThreshold=(float)(30.* CV_PI/180.),float sigmaDepth=0.04f,float sigmaSpatial=4.5f,int kernelSize=7,const std::vector<int> & iterCounts=std::vector<int> ())
```

Комментарий исходника

```
Constructor.
@param cameraMatrix Camera matrix
@param maxDistDiff Correspondences between pixels of two given frames will be filtered out
                    if their depth difference is larger than maxDepthDiff
@param angleThreshold Correspondence will be filtered out
                    if an angle between their normals is bigger than threshold
@param sigmaDepth Depth sigma in meters for bilateral smooth
@param sigmaSpatial Spatial sigma in pixels for bilateral smooth
@param kernelSize Kernel size in pixels for bilateral smooth
@param iterCounts Count of iterations on each pyramid level
```

<a id="sym-716089"></a>

## cv::rgbd::FastICPOdometry::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1062 · prototype

```
CV_WRAP Ptr<FastICPOdometry> cv::rgbd::FastICPOdometry::create(const Mat & cameraMatrix,float maxDistDiff=Odometry::DEFAULT_MAX_DEPTH_DIFF (),float angleThreshold=(float)(30.* CV_PI/180.),float sigmaDepth=0.04f,float sigmaSpatial=4.5f,int kernelSize=7,const std::vector<int> & iterCounts=std::vector<int> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-716090"></a>

## cv::rgbd::FastICPOdometry::prepareFrameCache

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1070 · prototype

```
CV_WRAP Size cv::rgbd::FastICPOdometry::prepareFrameCache(Ptr<OdometryFrame> & frame,int cacheType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716091"></a>

## cv::rgbd::FastICPOdometry::getCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1072 · function

```
CV_WRAP cv::Mat cv::rgbd::FastICPOdometry::getCameraMatrix() const
```

Границы Ctags · строки 1072–1075

```
1074 Возвращает cameraMatrix
```

<a id="sym-716092"></a>

## cv::rgbd::FastICPOdometry::setCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1076 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setCameraMatrix(const cv::Mat & val)
```

Выполняет присваивание cameraMatrix из val. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1076–1079

```
1078 Записывает в cameraMatrix значение val
```

<a id="sym-716093"></a>

## cv::rgbd::FastICPOdometry::getMaxDistDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1080 · function

```
CV_WRAP double cv::rgbd::FastICPOdometry::getMaxDistDiff() const
```

AST · строки 1080–1083

```
1082 Возвращает maxDistDiff
```

<a id="sym-716094"></a>

## cv::rgbd::FastICPOdometry::setMaxDistDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1084 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setMaxDistDiff(float val)
```

Выполняет присваивание maxDistDiff из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1084–1087

```
1086 Записывает в maxDistDiff значение val
```

<a id="sym-716095"></a>

## cv::rgbd::FastICPOdometry::getAngleThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1088 · function

```
CV_WRAP float cv::rgbd::FastICPOdometry::getAngleThreshold() const
```

AST · строки 1088–1091

```
1090 Возвращает angleThreshold
```

<a id="sym-716096"></a>

## cv::rgbd::FastICPOdometry::setAngleThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1092 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setAngleThreshold(float f)
```

Выполняет присваивание angleThreshold из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1092–1095

```
1094 Записывает в angleThreshold значение f
```

<a id="sym-716097"></a>

## cv::rgbd::FastICPOdometry::getSigmaDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1096 · function

```
CV_WRAP float cv::rgbd::FastICPOdometry::getSigmaDepth() const
```

AST · строки 1096–1099

```
1098 Возвращает sigmaDepth
```

<a id="sym-716098"></a>

## cv::rgbd::FastICPOdometry::setSigmaDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1100 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setSigmaDepth(float f)
```

Выполняет присваивание sigmaDepth из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1100–1103

```
1102 Записывает в sigmaDepth значение f
```

<a id="sym-716099"></a>

## cv::rgbd::FastICPOdometry::getSigmaSpatial

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1104 · function

```
CV_WRAP float cv::rgbd::FastICPOdometry::getSigmaSpatial() const
```

AST · строки 1104–1107

```
1106 Возвращает sigmaSpatial
```

<a id="sym-716100"></a>

## cv::rgbd::FastICPOdometry::setSigmaSpatial

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1108 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setSigmaSpatial(float f)
```

Выполняет присваивание sigmaSpatial из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1108–1111

```
1110 Записывает в sigmaSpatial значение f
```

<a id="sym-716101"></a>

## cv::rgbd::FastICPOdometry::getKernelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1112 · function

```
CV_WRAP int cv::rgbd::FastICPOdometry::getKernelSize() const
```

AST · строки 1112–1115

```
1114 Возвращает kernelSize
```

<a id="sym-716102"></a>

## cv::rgbd::FastICPOdometry::setKernelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1116 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setKernelSize(int f)
```

Выполняет присваивание kernelSize из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1116–1119

```
1118 Записывает в kernelSize значение f
```

<a id="sym-716103"></a>

## cv::rgbd::FastICPOdometry::getIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1120 · function

```
CV_WRAP cv::Mat cv::rgbd::FastICPOdometry::getIterationCounts() const
```

AST · строки 1120–1123

```
1122 Возвращает iterCounts
```

<a id="sym-716104"></a>

## cv::rgbd::FastICPOdometry::setIterationCounts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1124 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setIterationCounts(const cv::Mat & val)
```

Выполняет присваивание iterCounts из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1124–1127

```
1126 Записывает в iterCounts значение val
```

<a id="sym-716105"></a>

## cv::rgbd::FastICPOdometry::getTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1128 · function

```
CV_WRAP int cv::rgbd::FastICPOdometry::getTransformType() const
```

Границы Ctags · строки 1128–1131

```
1130 Возвращает Odometry::RIGID_BODY_MOTION
```

<a id="sym-716106"></a>

## cv::rgbd::FastICPOdometry::setTransformType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1132 · function

```
CV_WRAP void cv::rgbd::FastICPOdometry::setTransformType(int val)
```

Границы Ctags · строки 1132–1137

```
1134 Если (val != Odometry::RIGID_BODY_MOTION)
1135   Выбрасывает исключение — throw std::runtime_error("Rigid Body Motion is the only accepted transformation type" " for this odometry method");
```

<a id="sym-716107"></a>

## cv::rgbd::FastICPOdometry::checkParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1141 · prototype

```
void cv::rgbd::FastICPOdometry::checkParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716108"></a>

## cv::rgbd::FastICPOdometry::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1144 · prototype

```
bool cv::rgbd::FastICPOdometry::computeImpl(const Ptr<OdometryFrame> & srcFrame,const Ptr<OdometryFrame> & dstFrame,OutputArray Rt,const Mat & initRt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716109"></a>

## cv::rgbd::warpFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 1179 · prototype

```
CV_EXPORTS_W void cv::rgbd::warpFrame(const Mat & image,const Mat & depth,const Mat & mask,const Mat & Rt,const Mat & cameraMatrix,const Mat & distCoeff,OutputArray warpedImage,OutputArray warpedDepth=noArray (),OutputArray warpedMask=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-716110"></a>

## cv::kinfu::detail::PoseGraph::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 29 · prototype

```
Ptr<PoseGraph> cv::kinfu::detail::PoseGraph::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-716111"></a>

## cv::kinfu::detail::PoseGraph::~PoseGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 30 · prototype

```
cv::kinfu::detail::PoseGraph::~PoseGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-716112"></a>

## cv::kinfu::detail::PoseGraph::addNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 33 · prototype

```
void cv::kinfu::detail::PoseGraph::addNode(size_t _nodeId,const Affine3d & _pose,bool fixed)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716113"></a>

## cv::kinfu::detail::PoseGraph::isNodeExist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 34 · prototype

```
bool cv::kinfu::detail::PoseGraph::isNodeExist(size_t nodeId) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716114"></a>

## cv::kinfu::detail::PoseGraph::setNodeFixed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 35 · prototype

```
bool cv::kinfu::detail::PoseGraph::setNodeFixed(size_t nodeId,bool fixed)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716115"></a>

## cv::kinfu::detail::PoseGraph::isNodeFixed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 36 · prototype

```
bool cv::kinfu::detail::PoseGraph::isNodeFixed(size_t nodeId) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716116"></a>

## cv::kinfu::detail::PoseGraph::getNodePose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 37 · prototype

```
Affine3d cv::kinfu::detail::PoseGraph::getNodePose(size_t nodeId) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716117"></a>

## cv::kinfu::detail::PoseGraph::getNodesIds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 38 · prototype

```
std::vector<size_t> cv::kinfu::detail::PoseGraph::getNodesIds() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716118"></a>

## cv::kinfu::detail::PoseGraph::getNumNodes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 39 · prototype

```
size_t cv::kinfu::detail::PoseGraph::getNumNodes() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716119"></a>

## cv::kinfu::detail::PoseGraph::addEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 42 · prototype

```
void cv::kinfu::detail::PoseGraph::addEdge(size_t _sourceNodeId,size_t _targetNodeId,const Affine3f & _transformation,const Matx66f & _information=Matx66f::eye ())
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716120"></a>

## cv::kinfu::detail::PoseGraph::getEdgeStart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 44 · prototype

```
size_t cv::kinfu::detail::PoseGraph::getEdgeStart(size_t i) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716121"></a>

## cv::kinfu::detail::PoseGraph::getEdgeEnd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 45 · prototype

```
size_t cv::kinfu::detail::PoseGraph::getEdgeEnd(size_t i) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716122"></a>

## cv::kinfu::detail::PoseGraph::getNumEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 46 · prototype

```
size_t cv::kinfu::detail::PoseGraph::getNumEdges() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716123"></a>

## cv::kinfu::detail::PoseGraph::isValid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 49 · prototype

```
bool cv::kinfu::detail::PoseGraph::isValid() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716124"></a>

## cv::kinfu::detail::PoseGraph::optimize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 53 · prototype

```
int cv::kinfu::detail::PoseGraph::optimize(const cv::TermCriteria & tc=cv::TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,100,1e-6))
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716125"></a>

## cv::kinfu::detail::PoseGraph::calcEnergy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/detail/pose_graph.hpp, строка 56 · prototype

```
double cv::kinfu::detail::PoseGraph::calcEnergy() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716126"></a>

## cv::dynafu::DynaFu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 49 · prototype

```
CV_WRAP Ptr<DynaFu> cv::dynafu::DynaFu::create(const Ptr<kinfu::Params> & _params)
```

Реализация для этой записи пока не установлена.

<a id="sym-716127"></a>

## cv::dynafu::DynaFu::~DynaFu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 50 · prototype

```
cv::dynafu::DynaFu::~DynaFu()
```

Реализация для этой записи пока не установлена.

<a id="sym-716128"></a>

## cv::dynafu::DynaFu::getParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 53 · prototype

```
const kinfu::Params & cv::dynafu::DynaFu::getParams() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716129"></a>

## cv::dynafu::DynaFu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 65 · prototype

```
CV_WRAP void cv::dynafu::DynaFu::render(OutputArray image,const Matx44f & cameraPose=Matx44f::eye ()) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716130"></a>

## cv::dynafu::DynaFu::getCloud

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 75 · prototype

```
CV_WRAP void cv::dynafu::DynaFu::getCloud(OutputArray points,OutputArray normals) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716131"></a>

## cv::dynafu::DynaFu::getPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 83 · prototype

```
CV_WRAP void cv::dynafu::DynaFu::getPoints(OutputArray points) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716132"></a>

## cv::dynafu::DynaFu::getNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 89 · prototype

```
CV_WRAP void cv::dynafu::DynaFu::getNormals(InputArray points,OutputArray normals) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716133"></a>

## cv::dynafu::DynaFu::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 95 · prototype

```
CV_WRAP void cv::dynafu::DynaFu::reset()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716134"></a>

## cv::dynafu::DynaFu::getPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 98 · prototype

```
const Affine3f cv::dynafu::DynaFu::getPose() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716135"></a>

## cv::dynafu::DynaFu::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 108 · prototype

```
CV_WRAP bool cv::dynafu::DynaFu::update(InputArray depth)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716136"></a>

## cv::dynafu::DynaFu::getNodesPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 110 · prototype

```
std::vector<Point3f> cv::dynafu::DynaFu::getNodesPos() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716137"></a>

## cv::dynafu::DynaFu::marchCubes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 112 · prototype

```
void cv::dynafu::DynaFu::marchCubes(OutputArray vertices,OutputArray edges) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716138"></a>

## cv::dynafu::DynaFu::renderSurface

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/dynafu.hpp, строка 114 · prototype

```
void cv::dynafu::DynaFu::renderSurface(OutputArray depthImage,OutputArray vertImage,OutputArray normImage,bool warp=true)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716139"></a>

## cv::kinfu::Intr::Reprojector::Reprojector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 21 · function

```
cv::kinfu::Intr::Reprojector::Reprojector()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-716140"></a>

## cv::kinfu::Intr::Reprojector::Reprojector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 22 · function

```
cv::kinfu::Intr::Reprojector::Reprojector(Intr intr)
```

AST · строки 22–26

```
24 Операция — fxinv = 1.f/intr.fx, fyinv = 1.f/intr.fy
25 Операция — cx = intr.cx, cy = intr.cy
```

<a id="sym-716141"></a>

## cv::kinfu::Intr::Reprojector::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 28 · function

```
cv::Point3_<T> cv::kinfu::Intr::Reprojector::operator ()(cv::Point3_<T> p) const
```

AST · строки 28–33

```
30 Объявляет — T x = p.z * (p.x - cx) * fxinv;
31 Объявляет — T y = p.z * (p.y - cy) * fyinv;
32 Возвращает cv::Point3_<T>(x, y, p.z)
```

<a id="sym-716142"></a>

## cv::kinfu::Intr::Projector::Projector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 41 · function

```
cv::kinfu::Intr::Projector::Projector(Intr intr)
```

AST · строки 41–41

```
41 Инициализирует — : fx(intr.fx), fy(intr.fy), cx(intr.cx), cy(intr.cy)
41 Пустое тело функции.
```

<a id="sym-716143"></a>

## cv::kinfu::Intr::Projector::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 43 · function

```
cv::Point_<T> cv::kinfu::Intr::Projector::operator ()(cv::Point3_<T> p) const
```

AST · строки 43–49

```
45 Объявляет — T invz = T(1)/p.z;
46 Объявляет — T x = fx*(p.x*invz) + cx;
47 Объявляет — T y = fy*(p.y*invz) + cy;
48 Возвращает cv::Point_<T>(x, y)
```

<a id="sym-716144"></a>

## cv::kinfu::Intr::Projector::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 51 · function

```
cv::Point_<T> cv::kinfu::Intr::Projector::operator ()(cv::Point3_<T> p,cv::Point3_<T> & pixVec) const
```

AST · строки 51–58

```
53 Объявляет — T invz = T(1)/p.z;
54 Записывает в pixVec значение cv::Point3_<T>(p.x*invz, p.y*invz, 1)
55 Объявляет — T x = fx*pixVec.x + cx;
56 Объявляет — T y = fy*pixVec.y + cy;
57 Возвращает cv::Point_<T>(x, y)
```

<a id="sym-716145"></a>

## cv::kinfu::Intr::Intr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 61 · function

```
cv::kinfu::Intr::Intr()
```

AST · строки 61–61

```
61 Инициализирует — : fx(), fy(), cx(), cy()
61 Пустое тело функции.
```

<a id="sym-716146"></a>

## cv::kinfu::Intr::Intr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 62 · function

```
cv::kinfu::Intr::Intr(float _fx,float _fy,float _cx,float _cy)
```

AST · строки 62–62

```
62 Инициализирует — : fx(_fx), fy(_fy), cx(_cx), cy(_cy)
62 Пустое тело функции.
```

<a id="sym-716147"></a>

## cv::kinfu::Intr::Intr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 63 · function

```
cv::kinfu::Intr::Intr(cv::Matx33f m)
```

AST · строки 63–63

```
63 Инициализирует — : fx(m(0, 0)), fy(m(1, 1)), cx(m(0, 2)), cy(m(1, 2))
63 Пустое тело функции.
```

<a id="sym-716148"></a>

## cv::kinfu::Intr::scale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 65 · function

```
Intr cv::kinfu::Intr::scale(int pyr) const
```

AST · строки 65–69

```
67 Объявляет — float factor = (1.f /(1 << pyr));
68 Возвращает Intr(fx*factor, fy*factor, cx*factor, cy*factor)
```

<a id="sym-716149"></a>

## cv::kinfu::Intr::makeReprojector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 70 · function

```
Reprojector cv::kinfu::Intr::makeReprojector() const
```

Возвращает результат Reprojector с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Reprojector(*this)
```

<a id="sym-716150"></a>

## cv::kinfu::Intr::makeProjector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 71 · function

```
Projector cv::kinfu::Intr::makeProjector() const
```

Возвращает результат Projector с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает Projector(*this)
```

<a id="sym-716151"></a>

## cv::kinfu::Intr::getMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/intrinsics.hpp, строка 73 · function

```
cv::Matx33f cv::kinfu::Intr::getMat() const
```

Возвращает результат Matx33f с аргументами fx, 0, cx, 0, fy, cy, 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Matx33f(fx, 0, cx, 0, fy, cy, 0, 0, 1)
```

<a id="sym-716152"></a>

## cv::kinfu::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 22 · function

```
CV_WRAP cv::kinfu::Params::Params()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-716153"></a>

## cv::kinfu::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 30 · function

```
CV_WRAP cv::kinfu::Params::Params(Matx33f volumeInitialPoseRot,Vec3f volumeInitialPoseTransl)
```

Передаёт управление setInitialVolumePose с аргументами volumeInitialPoseRot,volumeInitialPoseTransl. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает setInitialVolumePose(volumeInitialPoseRot,volumeInitialPoseTransl)
```

<a id="sym-716154"></a>

## cv::kinfu::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 40 · function

```
CV_WRAP cv::kinfu::Params::Params(Matx44f volumeInitialPose)
```

Передаёт управление setInitialVolumePose с аргументами volumeInitialPose. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает setInitialVolumePose(volumeInitialPose)
```

<a id="sym-716155"></a>

## cv::kinfu::Params::setInitialVolumePose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 51 · prototype

```
CV_WRAP void cv::kinfu::Params::setInitialVolumePose(Matx33f R,Vec3f t)
```

Комментарий исходника

```
@brief Set Initial Volume Pose
Sets the initial pose of the TSDF volume.
@param R rotation matrix
@param t translation vector
```

<a id="sym-716156"></a>

## cv::kinfu::Params::setInitialVolumePose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 58 · prototype

```
CV_WRAP void cv::kinfu::Params::setInitialVolumePose(Matx44f homogen_tf)
```

Комментарий исходника

```
@brief Set Initial Volume Pose
Sets the initial pose of the TSDF volume.
@param homogen_tf 4 by 4 Homogeneous Transform matrix to set the intial pose of TSDF volume
```

<a id="sym-716157"></a>

## cv::kinfu::Params::defaultParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 64 · prototype

```
CV_WRAP Ptr<Params> cv::kinfu::Params::defaultParams()
```

Комментарий исходника

```
@brief Default parameters
A set of parameters which provides better model quality, can be very slow.
```

<a id="sym-716158"></a>

## cv::kinfu::Params::coarseParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 70 · prototype

```
CV_WRAP Ptr<Params> cv::kinfu::Params::coarseParams()
```

Комментарий исходника

```
@brief Coarse parameters
A set of parameters which provides better speed, can fail to match frames
in case of rapid sensor motion.
```

<a id="sym-716159"></a>

## cv::kinfu::Params::hashTSDFParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 75 · prototype

```
CV_WRAP Ptr<Params> cv::kinfu::Params::hashTSDFParams(bool isCoarse)
```

Комментарий исходника

```
@brief HashTSDF parameters
A set of parameters suitable for use with HashTSDFVolume
```

<a id="sym-716160"></a>

## cv::kinfu::Params::coloredTSDFParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 80 · prototype

```
CV_WRAP Ptr<Params> cv::kinfu::Params::coloredTSDFParams(bool isCoarse)
```

Комментарий исходника

```
@brief ColoredTSDF parameters
A set of parameters suitable for use with ColoredTSDFVolume
```

<a id="sym-716161"></a>

## cv::kinfu::KinFu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 195 · prototype

```
CV_WRAP Ptr<KinFu> cv::kinfu::KinFu::create(const Ptr<Params> & _params)
```

Реализация для этой записи пока не установлена.

<a id="sym-716162"></a>

## cv::kinfu::KinFu::~KinFu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 196 · prototype

```
cv::kinfu::KinFu::~KinFu()
```

Реализация для этой записи пока не установлена.

<a id="sym-716163"></a>

## cv::kinfu::KinFu::getParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 199 · prototype

```
const Params & cv::kinfu::KinFu::getParams() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716164"></a>

## cv::kinfu::KinFu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 209 · prototype

```
CV_WRAP void cv::kinfu::KinFu::render(OutputArray image) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716165"></a>

## cv::kinfu::KinFu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 221 · prototype

```
CV_WRAP void cv::kinfu::KinFu::render(OutputArray image,const Matx44f & cameraPose) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716166"></a>

## cv::kinfu::KinFu::getCloud

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 231 · prototype

```
CV_WRAP void cv::kinfu::KinFu::getCloud(OutputArray points,OutputArray normals) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716167"></a>

## cv::kinfu::KinFu::getPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 239 · prototype

```
CV_WRAP void cv::kinfu::KinFu::getPoints(OutputArray points) const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716168"></a>

## cv::kinfu::KinFu::getNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 245 · prototype

```
CV_WRAP void cv::kinfu::KinFu::getNormals(InputArray points,OutputArray normals) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716169"></a>

## cv::kinfu::KinFu::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 251 · prototype

```
CV_WRAP void cv::kinfu::KinFu::reset()
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716170"></a>

## cv::kinfu::KinFu::getPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 254 · prototype

```
const Affine3f cv::kinfu::KinFu::getPose() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716171"></a>

## cv::kinfu::KinFu::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/kinfu.hpp, строка 264 · prototype

```
CV_WRAP bool cv::kinfu::KinFu::update(InputArray depth)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716172"></a>

## cv::large_kinfu::Params::defaultParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 25 · prototype

```
CV_WRAP Ptr<Params> cv::large_kinfu::Params::defaultParams()
```

Комментарий исходника

```
@brief Default parameters
A set of parameters which provides better model quality, can be very slow.
```

<a id="sym-716173"></a>

## cv::large_kinfu::Params::coarseParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 31 · prototype

```
CV_WRAP Ptr<Params> cv::large_kinfu::Params::coarseParams()
```

Комментарий исходника

```
@brief Coarse parameters
A set of parameters which provides better speed, can fail to match frames
in case of rapid sensor motion.
```

<a id="sym-716174"></a>

## cv::large_kinfu::Params::hashTSDFParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 36 · prototype

```
CV_WRAP Ptr<Params> cv::large_kinfu::Params::hashTSDFParams(bool isCoarse)
```

Комментарий исходника

```
@brief HashTSDF parameters
A set of parameters suitable for use with HashTSDFVolume
```

<a id="sym-716175"></a>

## cv::large_kinfu::LargeKinfu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 123 · prototype

```
CV_WRAP Ptr<LargeKinfu> cv::large_kinfu::LargeKinfu::create(const Ptr<Params> & _params)
```

Реализация для этой записи пока не установлена.

<a id="sym-716176"></a>

## cv::large_kinfu::LargeKinfu::~LargeKinfu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 124 · prototype

```
cv::large_kinfu::LargeKinfu::~LargeKinfu()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-716177"></a>

## cv::large_kinfu::LargeKinfu::getParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 126 · prototype

```
const Params & cv::large_kinfu::LargeKinfu::getParams() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716178"></a>

## cv::large_kinfu::LargeKinfu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 128 · prototype

```
CV_WRAP void cv::large_kinfu::LargeKinfu::render(OutputArray image) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716179"></a>

## cv::large_kinfu::LargeKinfu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 129 · prototype

```
CV_WRAP void cv::large_kinfu::LargeKinfu::render(OutputArray image,const Matx44f & cameraPose) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716180"></a>

## cv::large_kinfu::LargeKinfu::getCloud

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 131 · prototype

```
CV_WRAP void cv::large_kinfu::LargeKinfu::getCloud(OutputArray points,OutputArray normals) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716181"></a>

## cv::large_kinfu::LargeKinfu::getPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 133 · prototype

```
CV_WRAP void cv::large_kinfu::LargeKinfu::getPoints(OutputArray points) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716182"></a>

## cv::large_kinfu::LargeKinfu::getNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 135 · prototype

```
CV_WRAP void cv::large_kinfu::LargeKinfu::getNormals(InputArray points,OutputArray normals) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716183"></a>

## cv::large_kinfu::LargeKinfu::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 137 · prototype

```
CV_WRAP void cv::large_kinfu::LargeKinfu::reset()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716184"></a>

## cv::large_kinfu::LargeKinfu::getPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 139 · prototype

```
const Affine3f cv::large_kinfu::LargeKinfu::getPose() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716185"></a>

## cv::large_kinfu::LargeKinfu::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/large_kinfu.hpp, строка 141 · prototype

```
CV_WRAP bool cv::large_kinfu::LargeKinfu::update(InputArray depth)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716186"></a>

## cv::linemod::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 32 · function

```
CV_WRAP cv::linemod::Feature::Feature()
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-716187"></a>

## cv::linemod::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 33 · prototype

```
CV_WRAP cv::linemod::Feature::Feature(int x,int y,int label)
```

Реализация для этой записи пока не установлена.

<a id="sym-716188"></a>

## cv::linemod::Feature::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 35 · prototype

```
void cv::linemod::Feature::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-716189"></a>

## cv::linemod::Feature::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 36 · prototype

```
void cv::linemod::Feature::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716190"></a>

## cv::linemod::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 39 · function

```
cv::linemod::Feature::Feature(int _x,int _y,int _label)
```

AST · строки 39–39

```
39 Инициализирует — : x(_x), y(_y), label(_label)
39 Пустое тело функции.
```

<a id="sym-716191"></a>

## cv::linemod::Template::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 48 · prototype

```
void cv::linemod::Template::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-716192"></a>

## cv::linemod::Template::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 49 · prototype

```
void cv::linemod::Template::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716193"></a>

## cv::linemod::QuantizedPyramid::~QuantizedPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 59 · function

```
cv::linemod::QuantizedPyramid::~QuantizedPyramid()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-716194"></a>

## cv::linemod::QuantizedPyramid::quantize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 67 · prototype

```
CV_WRAP void cv::linemod::QuantizedPyramid::quantize(CV_OUT Mat & dst) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716195"></a>

## cv::linemod::QuantizedPyramid::extractTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 74 · prototype

```
CV_WRAP bool cv::linemod::QuantizedPyramid::extractTemplate(CV_OUT Template & templ) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716196"></a>

## cv::linemod::QuantizedPyramid::pyrDown

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 81 · prototype

```
CV_WRAP void cv::linemod::QuantizedPyramid::pyrDown()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716197"></a>

## cv::linemod::QuantizedPyramid::Candidate::Candidate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 87 · prototype

```
cv::linemod::QuantizedPyramid::Candidate::Candidate(int x,int y,int label,float score)
```

[Разбор связанной реализации](symbols-0717.md#sym-716200)

<a id="sym-716198"></a>

## cv::linemod::QuantizedPyramid::Candidate::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 90 · function

```
bool cv::linemod::QuantizedPyramid::Candidate::operator <(const Candidate & rhs) const
```

Результат определяет оператор > для левого операнда score и правого операнда rhs.score.

AST · строки 90–93

```
92 Возвращает score > rhs.score
```

<a id="sym-716199"></a>

## cv::linemod::QuantizedPyramid::selectScatteredFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 107 · prototype

```
void cv::linemod::QuantizedPyramid::selectScatteredFeatures(const std::vector<Candidate> & candidates,std::vector<Feature> & features,size_t num_features,float distance)
```

Комментарий исходника

```
\brief Choose candidate features so that they are not bunched together.

\param[in]  candidates   Candidate features sorted by score.
\param[out] features     Destination vector of selected features.
\param[in]  num_features Number of candidates to select.
\param[in]  distance     Hint for desired distance between features.
```

<a id="sym-716200"></a>

## cv::linemod::QuantizedPyramid::Candidate::Candidate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 112 · function

```
cv::linemod::QuantizedPyramid::Candidate::Candidate(int x,int y,int label,float _score)
```

Границы Ctags · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-716201"></a>

## cv::linemod::Modality::~Modality

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 123 · function

```
cv::linemod::Modality::~Modality()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-716202"></a>

## cv::linemod::Modality::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 132 · function

```
CV_WRAP Ptr<QuantizedPyramid> cv::linemod::Modality::process(const Mat & src,const Mat & mask=Mat ()) const
```

Возвращает результат processImpl с аргументами src, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–136

```
135 Возвращает processImpl(src, mask)
```

<a id="sym-716203"></a>

## cv::linemod::Modality::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 138 · prototype

```
CV_WRAP String cv::linemod::Modality::name() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716204"></a>

## cv::linemod::Modality::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 140 · prototype

```
CV_WRAP void cv::linemod::Modality::read(const FileNode & fn)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716205"></a>

## cv::linemod::Modality::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 141 · prototype

```
void cv::linemod::Modality::write(FileStorage & fs) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716206"></a>

## cv::linemod::Modality::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 150 · prototype

```
CV_WRAP Ptr<Modality> cv::linemod::Modality::create(const String & modality_type)
```

Комментарий исходника

```
\brief Create modality by name.

The following modality types are supported:
- "ColorGradient"
- "DepthNormal"
```

<a id="sym-716207"></a>

## cv::linemod::Modality::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 155 · prototype

```
CV_WRAP Ptr<Modality> cv::linemod::Modality::create(const FileNode & fn)
```

Комментарий исходника

```
\brief Load a modality from file.
```

<a id="sym-716208"></a>

## cv::linemod::Modality::processImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 159 · prototype

```
Ptr<QuantizedPyramid> cv::linemod::Modality::processImpl(const Mat & src,const Mat & mask) const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716209"></a>

## cv::linemod::ColorGradient::ColorGradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 172 · prototype

```
cv::linemod::ColorGradient::ColorGradient()
```

Комментарий исходника

```
\brief Default constructor. Uses reasonable default parameter values.
```

<a id="sym-716210"></a>

## cv::linemod::ColorGradient::ColorGradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 182 · prototype

```
cv::linemod::ColorGradient::ColorGradient(float weak_threshold,size_t num_features,float strong_threshold)
```

Комментарий исходника

```
\brief Constructor.

\param weak_threshold   When quantizing, discard gradients with magnitude less than this.
\param num_features     How many features a template must contain.
\param strong_threshold Consider as candidate features only gradients whose norms are
                        larger than this.
```

<a id="sym-716211"></a>

## cv::linemod::ColorGradient::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 184 · prototype

```
CV_WRAP Ptr<ColorGradient> cv::linemod::ColorGradient::create(float weak_threshold,size_t num_features,float strong_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-716212"></a>

## cv::linemod::ColorGradient::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 186 · prototype

```
String cv::linemod::ColorGradient::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716213"></a>

## cv::linemod::ColorGradient::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 188 · prototype

```
void cv::linemod::ColorGradient::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-716214"></a>

## cv::linemod::ColorGradient::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 189 · prototype

```
void cv::linemod::ColorGradient::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716215"></a>

## cv::linemod::ColorGradient::processImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 196 · prototype

```
Ptr<QuantizedPyramid> cv::linemod::ColorGradient::processImpl(const Mat & src,const Mat & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716216"></a>

## cv::linemod::DepthNormal::DepthNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 209 · prototype

```
cv::linemod::DepthNormal::DepthNormal()
```

Комментарий исходника

```
\brief Default constructor. Uses reasonable default parameter values.
```

<a id="sym-716217"></a>

## cv::linemod::DepthNormal::DepthNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 221 · prototype

```
cv::linemod::DepthNormal::DepthNormal(int distance_threshold,int difference_threshold,size_t num_features,int extract_threshold)
```

Комментарий исходника

```
\brief Constructor.

\param distance_threshold   Ignore pixels beyond this distance.
\param difference_threshold When computing normals, ignore contributions of pixels whose
                            depth difference with the central pixel is above this threshold.
\param num_features         How many features a template must contain.
\param extract_threshold    Consider as candidate feature only if there are no differing
                            orientations within a distance of extract_threshold.
```

<a id="sym-716218"></a>

## cv::linemod::DepthNormal::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 224 · prototype

```
CV_WRAP Ptr<DepthNormal> cv::linemod::DepthNormal::create(int distance_threshold,int difference_threshold,size_t num_features,int extract_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-716219"></a>

## cv::linemod::DepthNormal::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 227 · prototype

```
String cv::linemod::DepthNormal::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716220"></a>

## cv::linemod::DepthNormal::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 229 · prototype

```
void cv::linemod::DepthNormal::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-716221"></a>

## cv::linemod::DepthNormal::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 230 · prototype

```
void cv::linemod::DepthNormal::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716222"></a>

## cv::linemod::DepthNormal::processImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 238 · prototype

```
Ptr<QuantizedPyramid> cv::linemod::DepthNormal::processImpl(const Mat & src,const Mat & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716223"></a>

## cv::linemod::colormap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 245 · prototype

```
CV_EXPORTS_W void cv::linemod::colormap(const Mat & quantized,CV_OUT Mat & dst)
```

Комментарий исходника

```
\brief Debug function to colormap a quantized image for viewing.
```

<a id="sym-716224"></a>

## cv::linemod::drawFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 254 · prototype

```
CV_EXPORTS_W void cv::linemod::drawFeatures(InputOutputArray img,const std::vector<Template> & templates,const Point2i & tl,int size=10)
```

Комментарий исходника

```
\brief Debug function to draw linemod features
@param img
@param templates see @ref Detector::addTemplate
@param tl template bbox top-left offset see @ref Detector::addTemplate
@param size marker size see @ref cv::drawMarker
```

<a id="sym-716225"></a>

## cv::linemod::Match::Match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 261 · function

```
CV_WRAP cv::linemod::Match::Match()
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-716226"></a>

## cv::linemod::Match::Match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 265 · prototype

```
CV_WRAP cv::linemod::Match::Match(int x,int y,float similarity,const String & class_id,int template_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-716227"></a>

## cv::linemod::Match::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 268 · function

```
bool cv::linemod::Match::operator <(const Match & rhs) const
```

AST · строки 268–275

```
271 Если (similarity != rhs.similarity)
272   Возвращает similarity > rhs.similarity
273 Иначе
274   Возвращает template_id < rhs.template_id
```

<a id="sym-716228"></a>

## cv::linemod::Match::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 277 · function

```
bool cv::linemod::Match::operator ==(const Match & rhs) const
```

AST · строки 277–280

```
279 Возвращает x == rhs.x && y == rhs.y && similarity == rhs.similarity && class_id == rhs.class_id
```

<a id="sym-716229"></a>

## cv::linemod::Match::Match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 290 · function

```
cv::linemod::Match::Match(int _x,int _y,float _similarity,const String & _class_id,int _template_id)
```

AST · строки 290–292

```
291 Инициализирует — : x(_x), y(_y), similarity(_similarity), class_id(_class_id), template_id(_template_id)
292 Пустое тело функции.
```

<a id="sym-716230"></a>

## cv::linemod::Detector::Detector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 304 · prototype

```
CV_WRAP cv::linemod::Detector::Detector()
```

Комментарий исходника

```
\brief Empty constructor, initialize with read().
```

<a id="sym-716231"></a>

## cv::linemod::Detector::Detector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 313 · prototype

```
CV_WRAP cv::linemod::Detector::Detector(const std::vector<Ptr<Modality>> & modalities,const std::vector<int> & T_pyramid)
```

Комментарий исходника

```
\brief Constructor.

\param modalities       Modalities to use (color gradients, depth normals, ...).
\param T_pyramid        Value of the sampling step T at each pyramid level. The
                        number of pyramid levels is T_pyramid.size().
```

<a id="sym-716232"></a>

## cv::linemod::Detector::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 330 · prototype

```
CV_WRAP void cv::linemod::Detector::match(const std::vector<Mat> & sources,float threshold,CV_OUT std::vector<Match> & matches,const std::vector<String> & class_ids=std::vector<String> (),OutputArrayOfArrays quantized_images=noArray (),const std::vector<Mat> & masks=std::vector<Mat> ()) const
```

Комментарий исходника

```
\brief Detect objects by template matching.

Matches globally at the lowest pyramid level, then refines locally stepping up the pyramid.

\param      sources   Source images, one for each modality.
\param      threshold Similarity threshold, a percentage between 0 and 100.
\param[out] matches   Template matches, sorted by similarity score.
\param      class_ids If non-empty, only search for the desired object classes.
\param[out] quantized_images Optionally return vector<Mat> of quantized images.
\param      masks     The masks for consideration during matching. The masks should be CV_8UC1
                      where 255 represents a valid pixel.  If non-empty, the vector must be
                      the same size as sources.  Each element must be
                      empty or the same size as its corresponding source.
```

<a id="sym-716233"></a>

## cv::linemod::Detector::addTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 345 · prototype

```
CV_WRAP int cv::linemod::Detector::addTemplate(const std::vector<Mat> & sources,const String & class_id,const Mat & object_mask,CV_OUT Rect * bounding_box=NULL)
```

Комментарий исходника

```
\brief Add new object template.

\param      sources      Source images, one for each modality.
\param      class_id     Object class ID.
\param      object_mask  Mask separating object from background.
\param[out] bounding_box Optionally return bounding box of the extracted features.

\return Template ID, or -1 if failed to extract a valid template.
```

<a id="sym-716234"></a>

## cv::linemod::Detector::addSyntheticTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 351 · prototype

```
CV_WRAP int cv::linemod::Detector::addSyntheticTemplate(const std::vector<Template> & templates,const String & class_id)
```

Комментарий исходника

```
\brief Add a new object template computed by external means.
```

<a id="sym-716235"></a>

## cv::linemod::Detector::getModalities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 359 · function

```
CV_WRAP const std::vector<Ptr<Modality>> & cv::linemod::Detector::getModalities() const
```

AST · строки 359–359

```
359 Возвращает modalities
```

<a id="sym-716236"></a>

## cv::linemod::Detector::getT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 364 · function

```
CV_WRAP int cv::linemod::Detector::getT(int pyramid_level) const
```

Возвращает результат индексирования T_at_level значением pyramid_level. Проверка допустимости индекса внутри оператора [] зависит от типа T_at_level.

AST · строки 364–364

```
364 Возвращает T_at_level[pyramid_level]
```

<a id="sym-716237"></a>

## cv::linemod::Detector::pyramidLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 369 · function

```
CV_WRAP int cv::linemod::Detector::pyramidLevels() const
```

AST · строки 369–369

```
369 Возвращает pyramid_levels
```

<a id="sym-716238"></a>

## cv::linemod::Detector::getTemplates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 377 · prototype

```
CV_WRAP const std::vector<Template> & cv::linemod::Detector::getTemplates(const String & class_id,int template_id) const
```

Комментарий исходника

```
\brief Get the template pyramid identified by template_id.

For example, with 2 modalities (Gradient, Normal) and two pyramid levels
(L0, L1), the order is (GradientL0, NormalL0, GradientL1, NormalL1).
```

<a id="sym-716239"></a>

## cv::linemod::Detector::numTemplates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 379 · prototype

```
CV_WRAP int cv::linemod::Detector::numTemplates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716240"></a>

## cv::linemod::Detector::numTemplates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 380 · prototype

```
CV_WRAP int cv::linemod::Detector::numTemplates(const String & class_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716241"></a>

## cv::linemod::Detector::numClasses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 381 · function

```
CV_WRAP int cv::linemod::Detector::numClasses() const
```

AST · строки 381–381

```
381 Возвращает static_cast<int>(class_templates.size())
```

<a id="sym-716242"></a>

## cv::linemod::Detector::classIds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 383 · prototype

```
CV_WRAP std::vector<String> cv::linemod::Detector::classIds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716243"></a>

## cv::linemod::Detector::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 385 · prototype

```
CV_WRAP void cv::linemod::Detector::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-716244"></a>

## cv::linemod::Detector::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 386 · prototype

```
void cv::linemod::Detector::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716245"></a>

## cv::linemod::Detector::readClass

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 388 · prototype

```
String cv::linemod::Detector::readClass(const FileNode & fn,const String & class_id_override="")
```

Реализация для этой записи пока не установлена.

<a id="sym-716246"></a>

## cv::linemod::Detector::writeClass

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 389 · prototype

```
void cv::linemod::Detector::writeClass(const String & class_id,FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716247"></a>

## cv::linemod::Detector::readClasses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 391 · prototype

```
CV_WRAP void cv::linemod::Detector::readClasses(const std::vector<String> & class_ids,const String & format="templates_%s.yml.gz")
```

Реализация для этой записи пока не установлена.

<a id="sym-716248"></a>

## cv::linemod::Detector::writeClasses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 393 · prototype

```
CV_WRAP void cv::linemod::Detector::writeClasses(const String & format="templates_%s.yml.gz") const
```

Реализация для этой записи пока не установлена.

<a id="sym-716249"></a>

## cv::linemod::Detector::matchClass

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 408 · prototype

```
void cv::linemod::Detector::matchClass(const LinearMemoryPyramid & lm_pyramid,const std::vector<Size> & sizes,float threshold,std::vector<Match> & matches,const String & class_id,const std::vector<TemplatePyramid> & template_pyramids) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716250"></a>

## cv::linemod::getDefaultLINE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 420 · prototype

```
CV_EXPORTS_W Ptr<linemod::Detector> cv::linemod::getDefaultLINE()
```

Комментарий исходника

```
\brief Factory function for detector using LINE algorithm with color gradients.

Default parameter settings suitable for VGA images.
```

<a id="sym-716251"></a>

## cv::linemod::getDefaultLINEMOD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/linemod.hpp, строка 428 · prototype

```
CV_EXPORTS_W Ptr<linemod::Detector> cv::linemod::getDefaultLINEMOD()
```

Комментарий исходника

```
\brief Factory function for detector using LINE-MOD algorithm with color gradients
and depth normals.

Default parameter settings suitable for VGA images.
```

<a id="sym-716252"></a>

## cv::kinfu::Volume::Volume

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 21 · function

```
cv::kinfu::Volume::Volume(float _voxelSize,Matx44f _pose,float _raycastStepFactor)
```

AST · строки 21–27

```
22 Инициализирует — : voxelSize(_voxelSize), voxelSizeInv(1.0f / voxelSize), pose(_pose), raycastStepFactor(_raycastStepFactor)
26 Пустое тело функции.
```

<a id="sym-716253"></a>

## cv::kinfu::Volume::~Volume

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 29 · function

```
cv::kinfu::Volume::~Volume()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-716254"></a>

## cv::kinfu::Volume::integrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 31 · prototype

```
void cv::kinfu::Volume::integrate(InputArray _depth,float depthFactor,const Matx44f & cameraPose,const kinfu::Intr & intrinsics,const int frameId=0)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716255"></a>

## cv::kinfu::Volume::integrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 33 · prototype

```
void cv::kinfu::Volume::integrate(InputArray _depth,InputArray _rgb,float depthFactor,const Matx44f & cameraPose,const kinfu::Intr & intrinsics,const Intr & rgb_intrinsics,const int frameId=0)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716256"></a>

## cv::kinfu::Volume::raycast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 36 · prototype

```
void cv::kinfu::Volume::raycast(const Matx44f & cameraPose,const kinfu::Intr & intrinsics,const Size & frameSize,OutputArray points,OutputArray normals) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716257"></a>

## cv::kinfu::Volume::raycast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 38 · prototype

```
void cv::kinfu::Volume::raycast(const Matx44f & cameraPose,const kinfu::Intr & intrinsics,const Size & frameSize,OutputArray points,OutputArray normals,OutputArray colors) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716258"></a>

## cv::kinfu::Volume::fetchNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 40 · prototype

```
void cv::kinfu::Volume::fetchNormals(InputArray points,OutputArray _normals) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716259"></a>

## cv::kinfu::Volume::fetchPointsNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 41 · prototype

```
void cv::kinfu::Volume::fetchPointsNormals(OutputArray points,OutputArray normals) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716260"></a>

## cv::kinfu::Volume::fetchPointsNormalsColors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 42 · function

```
void cv::kinfu::Volume::fetchPointsNormalsColors(OutputArray,OutputArray,OutputArray) const
```

Передаёт управление CV_Error с аргументами cv::Error::StsBadFunc, "This volume doesn't support vertex colors". Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает CV_Error(cv::Error::StsBadFunc, "This volume doesn't support vertex colors")
```

<a id="sym-716261"></a>

## cv::kinfu::Volume::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 46 · prototype

```
void cv::kinfu::Volume::reset()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716262"></a>

## cv::kinfu::VolumeParams::defaultParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 112 · prototype

```
CV_WRAP Ptr<VolumeParams> cv::kinfu::VolumeParams::defaultParams(VolumeType _volumeType)
```

Комментарий исходника

```
@brief Default set of parameters that provide higher quality reconstruction
at the cost of slow performance.
```

<a id="sym-716263"></a>

## cv::kinfu::VolumeParams::coarseParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 117 · prototype

```
CV_WRAP Ptr<VolumeParams> cv::kinfu::VolumeParams::coarseParams(VolumeType _volumeType)
```

Комментарий исходника

```
@brief Coarse set of parameters that provides relatively higher performance
at the cost of reconstrution quality.
```

<a id="sym-716264"></a>

## cv::kinfu::makeVolume

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 121 · prototype

```
Ptr<Volume> cv::kinfu::makeVolume(const VolumeParams & _volumeParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-716265"></a>

## cv::kinfu::makeVolume

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/volume.hpp, строка 122 · prototype

```
CV_EXPORTS_W Ptr<Volume> cv::kinfu::makeVolume(VolumeType _volumeType,float _voxelSize,Matx44f _pose,float _raycastStepFactor,float _truncDist,int _maxWeight,float _truncateThreshold,Vec3i _resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-716266"></a>

## cv::saliency::Saliency::~Saliency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 68 · prototype

```
cv::saliency::Saliency::~Saliency()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-716267"></a>

## cv::saliency::Saliency::computeSaliency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 76 · prototype

```
CV_WRAP bool cv::saliency::Saliency::computeSaliency(InputArray image,OutputArray saliencyMap)
```

Комментарий исходника

```
\brief Compute the saliency
\param image        The image.
\param saliencyMap      The computed saliency map.
\return true if the saliency map is computed, false otherwise
```

<a id="sym-716268"></a>

## cv::saliency::Saliency::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 80 · prototype

```
bool cv::saliency::Saliency::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716269"></a>

## cv::saliency::StaticSaliency::computeBinaryMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 104 · prototype

```
CV_WRAP bool cv::saliency::StaticSaliency::computeBinaryMap(InputArray _saliencyMap,OutputArray _binaryMap)
```

Комментарий исходника

```
@brief This function perform a binary map of given saliency map. This is obtained in this
way:

In a first step, to improve the definition of interest areas and facilitate identification of
targets, a segmentation by clustering is performed, using *K-means algorithm*. Then, to gain a
binary representation of clustered saliency map, since values of the map can vary according to
the characteristics of frame under analysis, it is not convenient to use a fixed threshold. So,
Otsu's algorithm* is used, which assumes that the image to be thresholded contains two classes
of pixels or bi-modal histograms (e.g. foreground and back-ground pixels); later on, the
algorithm calculates the optimal threshold separating those two classes, so that their
intra-class variance is minimal.

@param _saliencyMap the saliency map obtained through one of the specialized algorithms
@param _binaryMap the binary map
```

<a id="sym-716270"></a>

## cv::saliency::StaticSaliency::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 106 · prototype

```
bool cv::saliency::StaticSaliency::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716271"></a>

## cv::saliency::MotionSaliency::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 115 · prototype

```
bool cv::saliency::MotionSaliency::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716272"></a>

## cv::saliency::Objectness::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencyBaseClasses.hpp, строка 124 · prototype

```
bool cv::saliency::Objectness::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716273"></a>

## cv::saliency::StaticSaliencySpectralResidual::StaticSaliencySpectralResidual

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 73 · prototype

```
cv::saliency::StaticSaliencySpectralResidual::StaticSaliencySpectralResidual()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается StaticSaliencySpectralResidual(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716274"></a>

## cv::saliency::StaticSaliencySpectralResidual::~StaticSaliencySpectralResidual

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 74 · prototype

```
cv::saliency::StaticSaliencySpectralResidual::~StaticSaliencySpectralResidual()
```

Реализация для этой записи пока не установлена.

<a id="sym-716275"></a>

## cv::saliency::StaticSaliencySpectralResidual::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 76 · function

```
CV_WRAP Ptr<StaticSaliencySpectralResidual> cv::saliency::StaticSaliencySpectralResidual::create()
```

AST · строки 76–79

```
78 Возвращает makePtr<StaticSaliencySpectralResidual>()
```

<a id="sym-716276"></a>

## cv::saliency::StaticSaliencySpectralResidual::computeSaliency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 81 · function

```
CV_WRAP bool cv::saliency::StaticSaliencySpectralResidual::computeSaliency(InputArray image,OutputArray saliencyMap)
```

AST · строки 81–87

```
83 Если ( image.empty() )
84   Возвращает false
86 Возвращает computeSaliencyImpl( image, saliencyMap )
```

<a id="sym-716277"></a>

## cv::saliency::StaticSaliencySpectralResidual::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 89 · prototype

```
CV_WRAP void cv::saliency::StaticSaliencySpectralResidual::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-716278"></a>

## cv::saliency::StaticSaliencySpectralResidual::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 90 · prototype

```
void cv::saliency::StaticSaliencySpectralResidual::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716279"></a>

## cv::saliency::StaticSaliencySpectralResidual::getImageWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 92 · function

```
CV_WRAP int cv::saliency::StaticSaliencySpectralResidual::getImageWidth() const
```

AST · строки 92–95

```
94 Возвращает resImWidth
```

<a id="sym-716280"></a>

## cv::saliency::StaticSaliencySpectralResidual::setImageWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 96 · function

```
CV_WRAP void cv::saliency::StaticSaliencySpectralResidual::setImageWidth(int val)
```

Выполняет присваивание resImWidth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в resImWidth значение val
```

<a id="sym-716281"></a>

## cv::saliency::StaticSaliencySpectralResidual::getImageHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 100 · function

```
CV_WRAP int cv::saliency::StaticSaliencySpectralResidual::getImageHeight() const
```

AST · строки 100–103

```
102 Возвращает resImHeight
```

<a id="sym-716282"></a>

## cv::saliency::StaticSaliencySpectralResidual::setImageHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 104 · function

```
CV_WRAP void cv::saliency::StaticSaliencySpectralResidual::setImageHeight(int val)
```

Выполняет присваивание resImHeight из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в resImHeight значение val
```

<a id="sym-716283"></a>

## cv::saliency::StaticSaliencySpectralResidual::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 110 · prototype

```
bool cv::saliency::StaticSaliencySpectralResidual::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 86](symbols-0717.md#sym-716276)

<a id="sym-716284"></a>

## cv::saliency::StaticSaliencyFineGrained::StaticSaliencyFineGrained

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 126 · prototype

```
cv::saliency::StaticSaliencyFineGrained::StaticSaliencyFineGrained()
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается StaticSaliencyFineGrained(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716285"></a>

## cv::saliency::StaticSaliencyFineGrained::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 128 · function

```
CV_WRAP Ptr<StaticSaliencyFineGrained> cv::saliency::StaticSaliencyFineGrained::create()
```

AST · строки 128–131

```
130 Возвращает makePtr<StaticSaliencyFineGrained>()
```

<a id="sym-716286"></a>

## cv::saliency::StaticSaliencyFineGrained::computeSaliency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 133 · function

```
CV_WRAP bool cv::saliency::StaticSaliencyFineGrained::computeSaliency(InputArray image,OutputArray saliencyMap)
```

AST · строки 133–139

```
135 Если ( image.empty() )
136   Возвращает false
138 Возвращает computeSaliencyImpl( image, saliencyMap )
```

<a id="sym-716287"></a>

## cv::saliency::StaticSaliencyFineGrained::~StaticSaliencyFineGrained

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 140 · prototype

```
cv::saliency::StaticSaliencyFineGrained::~StaticSaliencyFineGrained()
```

Реализация для этой записи пока не установлена.

<a id="sym-716288"></a>

## cv::saliency::StaticSaliencyFineGrained::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 143 · prototype

```
bool cv::saliency::StaticSaliencyFineGrained::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-0717.md#sym-716286)

<a id="sym-716289"></a>

## cv::saliency::StaticSaliencyFineGrained::calcIntensityChannel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 146 · prototype

```
void cv::saliency::StaticSaliencyFineGrained::calcIntensityChannel(Mat src,Mat dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716290"></a>

## cv::saliency::StaticSaliencyFineGrained::copyImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 147 · prototype

```
void cv::saliency::StaticSaliencyFineGrained::copyImage(Mat src,Mat dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716291"></a>

## cv::saliency::StaticSaliencyFineGrained::getIntensityScaled

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 148 · prototype

```
void cv::saliency::StaticSaliencyFineGrained::getIntensityScaled(Mat integralImage,Mat gray,Mat saliencyOn,Mat saliencyOff,int neighborhood)
```

Реализация для этой записи пока не установлена.

<a id="sym-716292"></a>

## cv::saliency::StaticSaliencyFineGrained::getMean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 149 · prototype

```
float cv::saliency::StaticSaliencyFineGrained::getMean(Mat srcArg,Point2i PixArg,int neighbourhood,int centerVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-716293"></a>

## cv::saliency::StaticSaliencyFineGrained::mixScales

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 150 · prototype

```
void cv::saliency::StaticSaliencyFineGrained::mixScales(Mat * saliencyOn,Mat intensityOn,Mat * saliencyOff,Mat intensityOff,const int numScales)
```

Реализация для этой записи пока не установлена.

<a id="sym-716294"></a>

## cv::saliency::StaticSaliencyFineGrained::mixOnOff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 151 · prototype

```
void cv::saliency::StaticSaliencyFineGrained::mixOnOff(Mat intensityOn,Mat intensityOff,Mat intensity)
```

Реализация для этой записи пока не установлена.

<a id="sym-716295"></a>

## cv::saliency::StaticSaliencyFineGrained::getIntensity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 152 · prototype

```
void cv::saliency::StaticSaliencyFineGrained::getIntensity(Mat srcArg,Mat dstArg,Mat dstOnArg,Mat dstOffArg,bool generateOnOff)
```

Реализация для этой записи пока не установлена.

<a id="sym-716296"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::MotionSaliencyBinWangApr2014

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 172 · prototype

```
cv::saliency::MotionSaliencyBinWangApr2014::MotionSaliencyBinWangApr2014()
```

Вхождение вызова · строки 172–172

```
172 В теле другой функции вызывается MotionSaliencyBinWangApr2014(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716297"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::~MotionSaliencyBinWangApr2014

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 173 · prototype

```
cv::saliency::MotionSaliencyBinWangApr2014::~MotionSaliencyBinWangApr2014()
```

Реализация для этой записи пока не установлена.

<a id="sym-716298"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 175 · function

```
CV_WRAP Ptr<MotionSaliencyBinWangApr2014> cv::saliency::MotionSaliencyBinWangApr2014::create()
```

AST · строки 175–178

```
177 Возвращает makePtr<MotionSaliencyBinWangApr2014>()
```

<a id="sym-716299"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::computeSaliency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 180 · function

```
CV_WRAP bool cv::saliency::MotionSaliencyBinWangApr2014::computeSaliency(InputArray image,OutputArray saliencyMap)
```

AST · строки 180–186

```
182 Если ( image.empty() )
183   Возвращает false
185 Возвращает computeSaliencyImpl( image, saliencyMap )
```

<a id="sym-716300"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::setImagesize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 193 · prototype

```
CV_WRAP void cv::saliency::MotionSaliencyBinWangApr2014::setImagesize(int W,int H)
```

Комментарий исходника

```
@brief This is a utility function that allows to set the correct size (taken from the input image) in the
corresponding variables that will be used to size the data structures of the algorithm.
@param W width of input image
@param H height of input image
```

<a id="sym-716301"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 197 · prototype

```
CV_WRAP bool cv::saliency::MotionSaliencyBinWangApr2014::init()
```

Комментарий исходника

```
@brief This function allows the correct initialization of all data structures that will be used by the
algorithm.
```

<a id="sym-716302"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::getImageWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 199 · function

```
CV_WRAP int cv::saliency::MotionSaliencyBinWangApr2014::getImageWidth() const
```

AST · строки 199–202

```
201 Возвращает imageWidth
```

<a id="sym-716303"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::setImageWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 203 · function

```
CV_WRAP void cv::saliency::MotionSaliencyBinWangApr2014::setImageWidth(int val)
```

Выполняет присваивание imageWidth из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в imageWidth значение val
```

<a id="sym-716304"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::getImageHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 207 · function

```
CV_WRAP int cv::saliency::MotionSaliencyBinWangApr2014::getImageHeight() const
```

AST · строки 207–210

```
209 Возвращает imageHeight
```

<a id="sym-716305"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::setImageHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 211 · function

```
CV_WRAP void cv::saliency::MotionSaliencyBinWangApr2014::setImageHeight(int val)
```

Выполняет присваивание imageHeight из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в imageHeight значение val
```

<a id="sym-716306"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 225 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::computeSaliencyImpl(InputArray image,OutputArray saliencyMap)
```

Комментарий исходника

```
@brief Performs all the operations and calls all internal functions necessary for the accomplishment of the
Fast Self-tuning Background Subtraction Algorithm algorithm.
@param image input image. According to the needs of this specialized algorithm, the param image is a
single *Mat*.
@param saliencyMap Saliency Map. Is a binarized map that, in accordance with the nature of the algorithm, highlights the moving objects or areas of change in the scene.
The saliency map is given by a single *Mat* (one for each frame of an hypothetical video
stream).
```

<a id="sym-716307"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::fullResolutionDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 230 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::fullResolutionDetection(const Mat & image,Mat & highResBFMask)
```

Комментарий исходника

```
classification (and adaptation) functions
```

<a id="sym-716308"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::lowResolutionDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 231 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::lowResolutionDetection(const Mat & image,Mat & lowResBFMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716309"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::templateOrdering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 234 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::templateOrdering()
```

Комментарий исходника

```
Background model maintenance functions
```

<a id="sym-716310"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::templateReplacement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 235 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::templateReplacement(const Mat & finalBFMask,const Mat & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-716311"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::activityControl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 238 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::activityControl(const Mat & current_noisePixelsMask)
```

Комментарий исходника

```
Decision threshold adaptation and Activity control function
```

<a id="sym-716312"></a>

## cv::saliency::MotionSaliencyBinWangApr2014::decisionThresholdAdaptation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 239 · prototype

```
bool cv::saliency::MotionSaliencyBinWangApr2014::decisionThresholdAdaptation()
```

Реализация для этой записи пока не установлена.

<a id="sym-716313"></a>

## cv::saliency::ObjectnessBING::ObjectnessBING

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 295 · prototype

```
cv::saliency::ObjectnessBING::ObjectnessBING()
```

Вхождение вызова · строки 295–295

```
295 В теле другой функции вызывается ObjectnessBING(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716314"></a>

## cv::saliency::ObjectnessBING::~ObjectnessBING

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 296 · prototype

```
cv::saliency::ObjectnessBING::~ObjectnessBING()
```

Реализация для этой записи пока не установлена.

<a id="sym-716315"></a>

## cv::saliency::ObjectnessBING::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 298 · function

```
CV_WRAP Ptr<ObjectnessBING> cv::saliency::ObjectnessBING::create()
```

AST · строки 298–301

```
300 Возвращает makePtr<ObjectnessBING>()
```

<a id="sym-716316"></a>

## cv::saliency::ObjectnessBING::computeSaliency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 303 · function

```
CV_WRAP bool cv::saliency::ObjectnessBING::computeSaliency(InputArray image,OutputArray saliencyMap)
```

AST · строки 303–309

```
305 Если ( image.empty() )
306   Возвращает false
308 Возвращает computeSaliencyImpl( image, saliencyMap )
```

<a id="sym-716317"></a>

## cv::saliency::ObjectnessBING::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 311 · prototype

```
CV_WRAP void cv::saliency::ObjectnessBING::read()
```

Реализация для этой записи пока не установлена.

<a id="sym-716318"></a>

## cv::saliency::ObjectnessBING::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 312 · prototype

```
CV_WRAP void cv::saliency::ObjectnessBING::write() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716319"></a>

## cv::saliency::ObjectnessBING::getobjectnessValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 320 · prototype

```
CV_WRAP std::vector<float> cv::saliency::ObjectnessBING::getobjectnessValues()
```

Комментарий исходника

```
@brief Return the list of the rectangles' objectness value,

in the same order as the *vector\<Vec4i\> objectnessBoundingBox* returned by the algorithm (in
computeSaliencyImpl function). The bigger value these scores are, it is more likely to be an
object window.
```

<a id="sym-716320"></a>

## cv::saliency::ObjectnessBING::setTrainingPath

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 326 · prototype

```
CV_WRAP void cv::saliency::ObjectnessBING::setTrainingPath(const String & trainingPath)
```

Комментарий исходника

```
@brief This is a utility function that allows to set the correct path from which the algorithm will load
the trained model.
@param trainingPath trained model path
```

<a id="sym-716321"></a>

## cv::saliency::ObjectnessBING::setBBResDir

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 335 · prototype

```
CV_WRAP void cv::saliency::ObjectnessBING::setBBResDir(const String & resultsDir)
```

Комментарий исходника

```
@brief This is a utility function that allows to set an arbitrary path in which the algorithm will save the
optional results

(ie writing on file the total number and the list of rectangles returned by objectess, one for
each row).
@param resultsDir results' folder path
```

<a id="sym-716322"></a>

## cv::saliency::ObjectnessBING::getBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 337 · function

```
CV_WRAP double cv::saliency::ObjectnessBING::getBase() const
```

AST · строки 337–340

```
339 Возвращает _base
```

<a id="sym-716323"></a>

## cv::saliency::ObjectnessBING::setBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 341 · function

```
CV_WRAP void cv::saliency::ObjectnessBING::setBase(double val)
```

Выполняет присваивание _base из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в _base значение val
```

<a id="sym-716324"></a>

## cv::saliency::ObjectnessBING::getNSS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 345 · function

```
CV_WRAP int cv::saliency::ObjectnessBING::getNSS() const
```

AST · строки 345–348

```
347 Возвращает _NSS
```

<a id="sym-716325"></a>

## cv::saliency::ObjectnessBING::setNSS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 349 · function

```
CV_WRAP void cv::saliency::ObjectnessBING::setNSS(int val)
```

Выполняет присваивание _NSS из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–352

```
351 Записывает в _NSS значение val
```

<a id="sym-716326"></a>

## cv::saliency::ObjectnessBING::getW

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 353 · function

```
CV_WRAP int cv::saliency::ObjectnessBING::getW() const
```

AST · строки 353–356

```
355 Возвращает _W
```

<a id="sym-716327"></a>

## cv::saliency::ObjectnessBING::setW

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 357 · function

```
CV_WRAP void cv::saliency::ObjectnessBING::setW(int val)
```

Выполняет присваивание _W из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в _W значение val
```

<a id="sym-716328"></a>

## cv::saliency::ObjectnessBING::computeSaliencyImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 372 · prototype

```
bool cv::saliency::ObjectnessBING::computeSaliencyImpl(InputArray image,OutputArray objectnessBoundingBox)
```

Комментарий исходника

```
@brief Performs all the operations and calls all internal functions necessary for the
accomplishment of the Binarized normed gradients algorithm.

@param image input image. According to the needs of this specialized algorithm, the param image is a
single *Mat*
@param objectnessBoundingBox objectness Bounding Box vector. According to the result given by this
specialized algorithm, the objectnessBoundingBox is a *vector\<Vec4i\>*. Each bounding box is
represented by a *Vec4i* for (minX, minY, maxX, maxY).
```

<a id="sym-716329"></a>

## cv::saliency::ObjectnessBING::FilterTIG::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 379 · prototype

```
void cv::saliency::ObjectnessBING::FilterTIG::update(Mat & w)
```

Реализация для этой записи пока не установлена.

<a id="sym-716330"></a>

## cv::saliency::ObjectnessBING::FilterTIG::matchTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 382 · prototype

```
Mat cv::saliency::ObjectnessBING::FilterTIG::matchTemplate(const Mat & mag1u)
```

Комментарий исходника

```
For a W by H gradient magnitude map, find a W-7 by H-7 CV_32F matching score map
```

<a id="sym-716331"></a>

## cv::saliency::ObjectnessBING::FilterTIG::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 384 · prototype

```
float cv::saliency::ObjectnessBING::FilterTIG::dot(int64_t tig1,int64_t tig2,int64_t tig4,int64_t tig8)
```

Реализация для этой записи пока не установлена.

<a id="sym-716332"></a>

## cv::saliency::ObjectnessBING::FilterTIG::reconstruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 385 · prototype

```
void cv::saliency::ObjectnessBING::FilterTIG::reconstruct(Mat & w)
```

Реализация для этой записи пока не установлена.

<a id="sym-716333"></a>

## cv::saliency::ObjectnessBING::ValStructVec::ValStructVec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 400 · prototype

```
cv::saliency::ObjectnessBING::ValStructVec::ValStructVec()
```

Реализация для этой записи пока не установлена.

<a id="sym-716334"></a>

## cv::saliency::ObjectnessBING::ValStructVec::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 401 · prototype

```
int cv::saliency::ObjectnessBING::ValStructVec::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716335"></a>

## cv::saliency::ObjectnessBING::ValStructVec::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 402 · prototype

```
void cv::saliency::ObjectnessBING::ValStructVec::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-716336"></a>

## cv::saliency::ObjectnessBING::ValStructVec::reserve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 403 · prototype

```
void cv::saliency::ObjectnessBING::ValStructVec::reserve(int resSz)
```

Реализация для этой записи пока не установлена.

<a id="sym-716337"></a>

## cv::saliency::ObjectnessBING::ValStructVec::pushBack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 404 · prototype

```
void cv::saliency::ObjectnessBING::ValStructVec::pushBack(const VT & val,const ST & structVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-716338"></a>

## cv::saliency::ObjectnessBING::ValStructVec::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 405 · prototype

```
const VT & cv::saliency::ObjectnessBING::ValStructVec::operator ()(int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716339"></a>

## cv::saliency::ObjectnessBING::ValStructVec::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 406 · prototype

```
const ST & cv::saliency::ObjectnessBING::ValStructVec::operator [](int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716340"></a>

## cv::saliency::ObjectnessBING::ValStructVec::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 407 · prototype

```
VT & cv::saliency::ObjectnessBING::ValStructVec::operator ()(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-716341"></a>

## cv::saliency::ObjectnessBING::ValStructVec::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 408 · prototype

```
ST & cv::saliency::ObjectnessBING::ValStructVec::operator [](int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-716342"></a>

## cv::saliency::ObjectnessBING::ValStructVec::sort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 410 · prototype

```
void cv::saliency::ObjectnessBING::ValStructVec::sort(bool descendOrder=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-716343"></a>

## cv::saliency::ObjectnessBING::ValStructVec::getSortedStructVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 411 · prototype

```
const std::vector<ST> & cv::saliency::ObjectnessBING::ValStructVec::getSortedStructVal()
```

Реализация для этой записи пока не установлена.

<a id="sym-716344"></a>

## cv::saliency::ObjectnessBING::ValStructVec::getvalIdxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 412 · prototype

```
std::vector<std::pair<VT,int>> cv::saliency::ObjectnessBING::ValStructVec::getvalIdxes()
```

Реализация для этой записи пока не установлена.

<a id="sym-716345"></a>

## cv::saliency::ObjectnessBING::ValStructVec::append

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 413 · prototype

```
void cv::saliency::ObjectnessBING::ValStructVec::append(const ValStructVec<VT,ST> & newVals,int startV=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-716346"></a>

## cv::saliency::ObjectnessBING::ValStructVec::smaller

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 418 · function

```
bool cv::saliency::ObjectnessBING::ValStructVec::smaller()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 418–421

```
420 Возвращает true
```

<a id="sym-716347"></a>

## cv::saliency::ObjectnessBING::LoG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 455 · function

```
float cv::saliency::ObjectnessBING::LoG(float x,float y,float delta)
```

AST · строки 455–459

```
457 Объявляет — float d = - ( x * x + y * y ) / ( 2 * delta * delta );
458 Возвращает -1.0f / ( (float) ( CV_PI ) * (delta*delta*delta*delta) ) * ( 1 + d ) * exp( d )
```

<a id="sym-716348"></a>

## cv::saliency::ObjectnessBING::matRead

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 462 · prototype

```
bool cv::saliency::ObjectnessBING::matRead(const std::string & filename,Mat & M)
```

Комментарий исходника

```
Read matrix from binary file
```

<a id="sym-716349"></a>

## cv::saliency::ObjectnessBING::setColorSpace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 464 · prototype

```
void cv::saliency::ObjectnessBING::setColorSpace(int clr=MAXBGR)
```

Реализация для этой записи пока не установлена.

<a id="sym-716350"></a>

## cv::saliency::ObjectnessBING::loadTrainedModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 467 · prototype

```
int cv::saliency::ObjectnessBING::loadTrainedModel()
```

Комментарий исходника

```
Load trained model.
```

<a id="sym-716351"></a>

## cv::saliency::ObjectnessBING::getObjBndBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 472 · prototype

```
void cv::saliency::ObjectnessBING::getObjBndBoxes(Mat & img3u,ValStructVec<float,Vec4i> & valBoxes,int numDetPerSize=120)
```

Комментарий исходника

```
Get potential bounding boxes, each of which is represented by a Vec4i for (minX, minY, maxX, maxY).
The trained model should be prepared before calling this function: loadTrainedModel() or trainStageI() + trainStageII().
Use numDet to control the final number of proposed bounding boxes, and number of per size (scale and aspect ratio)
```

<a id="sym-716352"></a>

## cv::saliency::ObjectnessBING::getObjBndBoxesForSingleImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 473 · prototype

```
void cv::saliency::ObjectnessBING::getObjBndBoxesForSingleImage(Mat img,ValStructVec<float,Vec4i> & boxes,int numDetPerSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-716353"></a>

## cv::saliency::ObjectnessBING::filtersLoaded

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 475 · function

```
bool cv::saliency::ObjectnessBING::filtersLoaded()
```

AST · строки 475–479

```
477 Объявляет — int n = (int) _svmSzIdxs.size();
478 Возвращает n > 0 && _svmReW1f.size() == Size( 2, n ) && _svmFilter.size() == Size( _W, _W )
```

<a id="sym-716354"></a>

## cv::saliency::ObjectnessBING::predictBBoxSI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 480 · prototype

```
void cv::saliency::ObjectnessBING::predictBBoxSI(Mat & mag3u,ValStructVec<float,Vec4i> & valBoxes,std::vector<int> & sz,int NUM_WIN_PSZ=100,bool fast=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-716355"></a>

## cv::saliency::ObjectnessBING::predictBBoxSII

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 481 · prototype

```
void cv::saliency::ObjectnessBING::predictBBoxSII(ValStructVec<float,Vec4i> & valBoxes,const std::vector<int> & sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-716356"></a>

## cv::saliency::ObjectnessBING::gradientMag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 484 · prototype

```
void cv::saliency::ObjectnessBING::gradientMag(Mat & imgBGR3u,Mat & mag1u)
```

Комментарий исходника

```
Calculate the image gradient: center option as in VLFeat
```

<a id="sym-716357"></a>

## cv::saliency::ObjectnessBING::gradientRGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 486 · prototype

```
void cv::saliency::ObjectnessBING::gradientRGB(Mat & bgr3u,Mat & mag1u)
```

Реализация для этой записи пока не установлена.

<a id="sym-716358"></a>

## cv::saliency::ObjectnessBING::gradientGray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 487 · prototype

```
void cv::saliency::ObjectnessBING::gradientGray(Mat & bgr3u,Mat & mag1u)
```

Реализация для этой записи пока не установлена.

<a id="sym-716359"></a>

## cv::saliency::ObjectnessBING::gradientHSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 488 · prototype

```
void cv::saliency::ObjectnessBING::gradientHSV(Mat & bgr3u,Mat & mag1u)
```

Реализация для этой записи пока не установлена.

<a id="sym-716360"></a>

## cv::saliency::ObjectnessBING::gradientXY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 489 · prototype

```
void cv::saliency::ObjectnessBING::gradientXY(Mat & x1i,Mat & y1i,Mat & mag1u)
```

Реализация для этой записи пока не установлена.

<a id="sym-716361"></a>

## cv::saliency::ObjectnessBING::bgrMaxDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 491 · function

```
int cv::saliency::ObjectnessBING::bgrMaxDist(const Vec3b & u,const Vec3b & v)
```

AST · строки 491–496

```
493 Объявляет — int b = abs( u[0] - v[0] ), g = abs( u[1] - v[1] ), r = abs( u[2] - v[2] );
494 Записывает в b значение max( b, g )
495 Возвращает max( b, r )
```

<a id="sym-716362"></a>

## cv::saliency::ObjectnessBING::vecDist3b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 497 · function

```
int cv::saliency::ObjectnessBING::vecDist3b(const Vec3b & u,const Vec3b & v)
```

AST · строки 497–500

```
499 Возвращает abs( u[0] - v[0] ) + abs( u[1] - v[1] ) + abs( u[2] - v[2] )
```

<a id="sym-716363"></a>

## cv::saliency::ObjectnessBING::nonMaxSup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/saliency/saliencySpecializedClasses.hpp, строка 503 · prototype

```
void cv::saliency::ObjectnessBING::nonMaxSup(Mat & matchCost1f,ValStructVec<float,Point> & matchCost,int NSS=1,int maxPoint=50,bool fast=true)
```

Комментарий исходника

```
Non-maximal suppress
```

<a id="sym-716364"></a>

## cv::EMDL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/emdL1.hpp, строка 66 · prototype

```
CV_EXPORTS float cv::EMDL1(InputArray signature1,InputArray signature2)
```

Комментарий исходника

```
@brief Computes the "minimal work" distance between two weighted point configurations base on the papers
"EMD-L1: An efficient and Robust Algorithm for comparing histogram-based descriptors", by Haibin
Ling and Kazunori Okuda; and "The Earth Mover's Distance is the Mallows Distance: Some Insights from
Statistics", by Elizaveta Levina and Peter Bickel.

@param signature1 First signature, a single column floating-point matrix. Each row is the value of
the histogram in each bin.
@param signature2 Second signature of the same format and size as signature1.
```

<a id="sym-716365"></a>

## cv::HistogramCostExtractor::buildCostMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 60 · prototype

```
CV_WRAP void cv::HistogramCostExtractor::buildCostMatrix(InputArray descriptors1,InputArray descriptors2,OutputArray costMatrix)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716366"></a>

## cv::HistogramCostExtractor::setNDummies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 62 · prototype

```
CV_WRAP void cv::HistogramCostExtractor::setNDummies(int nDummies)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716367"></a>

## cv::HistogramCostExtractor::getNDummies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 63 · prototype

```
CV_WRAP int cv::HistogramCostExtractor::getNDummies() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716368"></a>

## cv::HistogramCostExtractor::setDefaultCost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 65 · prototype

```
CV_WRAP void cv::HistogramCostExtractor::setDefaultCost(float defaultCost)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716369"></a>

## cv::HistogramCostExtractor::getDefaultCost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 66 · prototype

```
CV_WRAP float cv::HistogramCostExtractor::getDefaultCost() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716370"></a>

## cv::NormHistogramCostExtractor::setNormFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 74 · prototype

```
CV_WRAP void cv::NormHistogramCostExtractor::setNormFlag(int flag)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716371"></a>

## cv::NormHistogramCostExtractor::getNormFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 75 · prototype

```
CV_WRAP int cv::NormHistogramCostExtractor::getNormFlag() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716372"></a>

## cv::createNormHistogramCostExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 79 · prototype

```
CV_EXPORTS_W Ptr<HistogramCostExtractor> cv::createNormHistogramCostExtractor(int flag=DIST_L2,int nDummies=25,float defaultCost=0.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-716373"></a>

## cv::EMDHistogramCostExtractor::setNormFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 86 · prototype

```
CV_WRAP void cv::EMDHistogramCostExtractor::setNormFlag(int flag)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716374"></a>

## cv::EMDHistogramCostExtractor::getNormFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 87 · prototype

```
CV_WRAP int cv::EMDHistogramCostExtractor::getNormFlag() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716375"></a>

## cv::createEMDHistogramCostExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 91 · prototype

```
CV_EXPORTS_W Ptr<HistogramCostExtractor> cv::createEMDHistogramCostExtractor(int flag=DIST_L2,int nDummies=25,float defaultCost=0.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-716376"></a>

## cv::createChiHistogramCostExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 98 · prototype

```
CV_EXPORTS_W Ptr<HistogramCostExtractor> cv::createChiHistogramCostExtractor(int nDummies=25,float defaultCost=0.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-716377"></a>

## cv::createEMDL1HistogramCostExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/hist_cost.hpp, строка 106 · prototype

```
CV_EXPORTS_W Ptr<HistogramCostExtractor> cv::createEMDL1HistogramCostExtractor(int nDummies=25,float defaultCost=0.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-716378"></a>

## cv::ShapeDistanceExtractor::computeDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 69 · prototype

```
CV_WRAP float cv::ShapeDistanceExtractor::computeDistance(InputArray contour1,InputArray contour2)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716379"></a>

## cv::ShapeContextDistanceExtractor::setAngularBins

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 89 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setAngularBins(int nAngularBins)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716380"></a>

## cv::ShapeContextDistanceExtractor::getAngularBins

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 90 · prototype

```
CV_WRAP int cv::ShapeContextDistanceExtractor::getAngularBins() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716381"></a>

## cv::ShapeContextDistanceExtractor::setRadialBins

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 97 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setRadialBins(int nRadialBins)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716382"></a>

## cv::ShapeContextDistanceExtractor::getRadialBins

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 98 · prototype

```
CV_WRAP int cv::ShapeContextDistanceExtractor::getRadialBins() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716383"></a>

## cv::ShapeContextDistanceExtractor::setInnerRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 104 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setInnerRadius(float innerRadius)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716384"></a>

## cv::ShapeContextDistanceExtractor::getInnerRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 105 · prototype

```
CV_WRAP float cv::ShapeContextDistanceExtractor::getInnerRadius() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716385"></a>

## cv::ShapeContextDistanceExtractor::setOuterRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 111 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setOuterRadius(float outerRadius)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716386"></a>

## cv::ShapeContextDistanceExtractor::getOuterRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 112 · prototype

```
CV_WRAP float cv::ShapeContextDistanceExtractor::getOuterRadius() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716387"></a>

## cv::ShapeContextDistanceExtractor::setRotationInvariant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 114 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setRotationInvariant(bool rotationInvariant)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716388"></a>

## cv::ShapeContextDistanceExtractor::getRotationInvariant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 115 · prototype

```
CV_WRAP bool cv::ShapeContextDistanceExtractor::getRotationInvariant() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716389"></a>

## cv::ShapeContextDistanceExtractor::setShapeContextWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 124 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setShapeContextWeight(float shapeContextWeight)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716390"></a>

## cv::ShapeContextDistanceExtractor::getShapeContextWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 125 · prototype

```
CV_WRAP float cv::ShapeContextDistanceExtractor::getShapeContextWeight() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716391"></a>

## cv::ShapeContextDistanceExtractor::setImageAppearanceWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 136 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setImageAppearanceWeight(float imageAppearanceWeight)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716392"></a>

## cv::ShapeContextDistanceExtractor::getImageAppearanceWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 137 · prototype

```
CV_WRAP float cv::ShapeContextDistanceExtractor::getImageAppearanceWeight() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716393"></a>

## cv::ShapeContextDistanceExtractor::setBendingEnergyWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 146 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setBendingEnergyWeight(float bendingEnergyWeight)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716394"></a>

## cv::ShapeContextDistanceExtractor::getBendingEnergyWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 147 · prototype

```
CV_WRAP float cv::ShapeContextDistanceExtractor::getBendingEnergyWeight() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716395"></a>

## cv::ShapeContextDistanceExtractor::setImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 155 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setImages(InputArray image1,InputArray image2)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716396"></a>

## cv::ShapeContextDistanceExtractor::getImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 156 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::getImages(OutputArray image1,OutputArray image2) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716397"></a>

## cv::ShapeContextDistanceExtractor::setIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 158 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setIterations(int iterations)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716398"></a>

## cv::ShapeContextDistanceExtractor::getIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 159 · prototype

```
CV_WRAP int cv::ShapeContextDistanceExtractor::getIterations() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716399"></a>

## cv::ShapeContextDistanceExtractor::setCostExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 166 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setCostExtractor(Ptr<HistogramCostExtractor> comparer)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716400"></a>

## cv::ShapeContextDistanceExtractor::getCostExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 167 · prototype

```
CV_WRAP Ptr<HistogramCostExtractor> cv::ShapeContextDistanceExtractor::getCostExtractor() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716401"></a>

## cv::ShapeContextDistanceExtractor::setStdDev

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 173 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setStdDev(float sigma)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716402"></a>

## cv::ShapeContextDistanceExtractor::getStdDev

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 174 · prototype

```
CV_WRAP float cv::ShapeContextDistanceExtractor::getStdDev() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716403"></a>

## cv::ShapeContextDistanceExtractor::setTransformAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 181 · prototype

```
CV_WRAP void cv::ShapeContextDistanceExtractor::setTransformAlgorithm(Ptr<ShapeTransformer> transformer)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716404"></a>

## cv::ShapeContextDistanceExtractor::getTransformAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 182 · prototype

```
CV_WRAP Ptr<ShapeTransformer> cv::ShapeContextDistanceExtractor::getTransformAlgorithm() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716405"></a>

## cv::createShapeContextDistanceExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 187 · prototype

```
CV_EXPORTS_W Ptr<ShapeContextDistanceExtractor> cv::createShapeContextDistanceExtractor(int nAngularBins=12,int nRadialBins=4,float innerRadius=0.2f,float outerRadius=2,int iterations=3,const Ptr<HistogramCostExtractor> & comparer=createChiHistogramCostExtractor (),const Ptr<ShapeTransformer> & transformer=createThinPlateSplineShapeTransformer ())
```

Реализация для этой записи пока не установлена.

<a id="sym-716406"></a>

## cv::HausdorffDistanceExtractor::setDistanceFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 208 · prototype

```
CV_WRAP void cv::HausdorffDistanceExtractor::setDistanceFlag(int distanceFlag)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716407"></a>

## cv::HausdorffDistanceExtractor::getDistanceFlag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 209 · prototype

```
CV_WRAP int cv::HausdorffDistanceExtractor::getDistanceFlag() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716408"></a>

## cv::HausdorffDistanceExtractor::setRankProportion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 217 · prototype

```
CV_WRAP void cv::HausdorffDistanceExtractor::setRankProportion(float rankProportion)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716409"></a>

## cv::HausdorffDistanceExtractor::getRankProportion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 218 · prototype

```
CV_WRAP float cv::HausdorffDistanceExtractor::getRankProportion() const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716410"></a>

## cv::createHausdorffDistanceExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_distance.hpp, строка 222 · prototype

```
CV_EXPORTS_W Ptr<HausdorffDistanceExtractor> cv::createHausdorffDistanceExtractor(int distanceFlag=cv::NORM_L2,float rankProp=0.6f)
```

Комментарий исходника

```
Constructor
```

<a id="sym-716411"></a>

## cv::ShapeTransformer::estimateTransformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 67 · prototype

```
CV_WRAP void cv::ShapeTransformer::estimateTransformation(InputArray transformingShape,InputArray targetShape,std::vector<DMatch> & matches)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716412"></a>

## cv::ShapeTransformer::applyTransformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 75 · prototype

```
CV_WRAP float cv::ShapeTransformer::applyTransformation(InputArray input,OutputArray output=noArray ())
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716413"></a>

## cv::ShapeTransformer::warpImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 85 · prototype

```
CV_WRAP void cv::ShapeTransformer::warpImage(InputArray transformingImage,OutputArray output,int flags=INTER_LINEAR,int borderMode=BORDER_CONSTANT,const Scalar & borderValue=Scalar ()) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716414"></a>

## cv::ThinPlateSplineShapeTransformer::setRegularizationParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 106 · prototype

```
CV_WRAP void cv::ThinPlateSplineShapeTransformer::setRegularizationParameter(double beta)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716415"></a>

## cv::ThinPlateSplineShapeTransformer::getRegularizationParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 107 · prototype

```
CV_WRAP double cv::ThinPlateSplineShapeTransformer::getRegularizationParameter() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716416"></a>

## cv::createThinPlateSplineShapeTransformer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 112 · prototype

```
CV_EXPORTS_W Ptr<ThinPlateSplineShapeTransformer> cv::createThinPlateSplineShapeTransformer(double regularizationParameter=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-716417"></a>

## cv::AffineTransformer::setFullAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 122 · prototype

```
CV_WRAP void cv::AffineTransformer::setFullAffine(bool fullAffine)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716418"></a>

## cv::AffineTransformer::getFullAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 123 · prototype

```
CV_WRAP bool cv::AffineTransformer::getFullAffine() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716419"></a>

## cv::createAffineTransformer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/shape/shape_transformer.hpp, строка 127 · prototype

```
CV_EXPORTS_W Ptr<AffineTransformer> cv::createAffineTransformer(bool fullAffine)
```

Комментарий исходника

```
Complete constructor
```

<a id="sym-716420"></a>

## cv::stereo::StereoMatcher::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 90 · prototype

```
void cv::stereo::StereoMatcher::compute(InputArray left,InputArray right,OutputArray disparity)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716421"></a>

## cv::stereo::StereoMatcher::getMinDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 93 · prototype

```
int cv::stereo::StereoMatcher::getMinDisparity() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716422"></a>

## cv::stereo::StereoMatcher::setMinDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 94 · prototype

```
void cv::stereo::StereoMatcher::setMinDisparity(int minDisparity)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716423"></a>

## cv::stereo::StereoMatcher::getNumDisparities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 96 · prototype

```
int cv::stereo::StereoMatcher::getNumDisparities() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716424"></a>

## cv::stereo::StereoMatcher::setNumDisparities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 97 · prototype

```
void cv::stereo::StereoMatcher::setNumDisparities(int numDisparities)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716425"></a>

## cv::stereo::StereoMatcher::getBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 99 · prototype

```
int cv::stereo::StereoMatcher::getBlockSize() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716426"></a>

## cv::stereo::StereoMatcher::setBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 100 · prototype

```
void cv::stereo::StereoMatcher::setBlockSize(int blockSize)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716427"></a>

## cv::stereo::StereoMatcher::getSpeckleWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 102 · prototype

```
int cv::stereo::StereoMatcher::getSpeckleWindowSize() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716428"></a>

## cv::stereo::StereoMatcher::setSpeckleWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 103 · prototype

```
void cv::stereo::StereoMatcher::setSpeckleWindowSize(int speckleWindowSize)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716429"></a>

## cv::stereo::StereoMatcher::getSpeckleRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 105 · prototype

```
int cv::stereo::StereoMatcher::getSpeckleRange() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716430"></a>

## cv::stereo::StereoMatcher::setSpeckleRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 106 · prototype

```
void cv::stereo::StereoMatcher::setSpeckleRange(int speckleRange)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716431"></a>

## cv::stereo::StereoMatcher::getDisp12MaxDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 108 · prototype

```
int cv::stereo::StereoMatcher::getDisp12MaxDiff() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716432"></a>

## cv::stereo::StereoMatcher::setDisp12MaxDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 109 · prototype

```
void cv::stereo::StereoMatcher::setDisp12MaxDiff(int disp12MaxDiff)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716433"></a>

## cv::stereo::StereoBinaryBM::getPreFilterType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 130 · prototype

```
int cv::stereo::StereoBinaryBM::getPreFilterType() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716434"></a>

## cv::stereo::StereoBinaryBM::setPreFilterType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 131 · prototype

```
void cv::stereo::StereoBinaryBM::setPreFilterType(int preFilterType)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716435"></a>

## cv::stereo::StereoBinaryBM::getPreFilterSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 133 · prototype

```
int cv::stereo::StereoBinaryBM::getPreFilterSize() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716436"></a>

## cv::stereo::StereoBinaryBM::setPreFilterSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 134 · prototype

```
void cv::stereo::StereoBinaryBM::setPreFilterSize(int preFilterSize)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716437"></a>

## cv::stereo::StereoBinaryBM::getPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 136 · prototype

```
int cv::stereo::StereoBinaryBM::getPreFilterCap() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716438"></a>

## cv::stereo::StereoBinaryBM::setPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 137 · prototype

```
void cv::stereo::StereoBinaryBM::setPreFilterCap(int preFilterCap)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716439"></a>

## cv::stereo::StereoBinaryBM::getTextureThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 139 · prototype

```
int cv::stereo::StereoBinaryBM::getTextureThreshold() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716440"></a>

## cv::stereo::StereoBinaryBM::setTextureThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 140 · prototype

```
void cv::stereo::StereoBinaryBM::setTextureThreshold(int textureThreshold)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716441"></a>

## cv::stereo::StereoBinaryBM::getUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 142 · prototype

```
int cv::stereo::StereoBinaryBM::getUniquenessRatio() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716442"></a>

## cv::stereo::StereoBinaryBM::setUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 143 · prototype

```
void cv::stereo::StereoBinaryBM::setUniquenessRatio(int uniquenessRatio)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716443"></a>

## cv::stereo::StereoBinaryBM::getSmallerBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 145 · prototype

```
int cv::stereo::StereoBinaryBM::getSmallerBlockSize() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716444"></a>

## cv::stereo::StereoBinaryBM::setSmallerBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 146 · prototype

```
void cv::stereo::StereoBinaryBM::setSmallerBlockSize(int blockSize)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716445"></a>

## cv::stereo::StereoBinaryBM::getScalleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 148 · prototype

```
int cv::stereo::StereoBinaryBM::getScalleFactor() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716446"></a>

## cv::stereo::StereoBinaryBM::setScalleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 149 · prototype

```
void cv::stereo::StereoBinaryBM::setScalleFactor(int factor)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716447"></a>

## cv::stereo::StereoBinaryBM::getSpekleRemovalTechnique

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 151 · prototype

```
int cv::stereo::StereoBinaryBM::getSpekleRemovalTechnique() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716448"></a>

## cv::stereo::StereoBinaryBM::setSpekleRemovalTechnique

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 152 · prototype

```
void cv::stereo::StereoBinaryBM::setSpekleRemovalTechnique(int factor)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716449"></a>

## cv::stereo::StereoBinaryBM::getUsePrefilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 154 · prototype

```
bool cv::stereo::StereoBinaryBM::getUsePrefilter() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716450"></a>

## cv::stereo::StereoBinaryBM::setUsePrefilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 155 · prototype

```
void cv::stereo::StereoBinaryBM::setUsePrefilter(bool factor)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716451"></a>

## cv::stereo::StereoBinaryBM::getBinaryKernelType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 157 · prototype

```
int cv::stereo::StereoBinaryBM::getBinaryKernelType() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716452"></a>

## cv::stereo::StereoBinaryBM::setBinaryKernelType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 158 · prototype

```
void cv::stereo::StereoBinaryBM::setBinaryKernelType(int value)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716453"></a>

## cv::stereo::StereoBinaryBM::getAgregationWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 160 · prototype

```
int cv::stereo::StereoBinaryBM::getAgregationWindowSize() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716454"></a>

## cv::stereo::StereoBinaryBM::setAgregationWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 161 · prototype

```
void cv::stereo::StereoBinaryBM::setAgregationWindowSize(int value)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716455"></a>

## cv::stereo::StereoBinaryBM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 175 · prototype

```
CV_EXPORTS Ptr<cv::stereo::StereoBinaryBM> cv::stereo::StereoBinaryBM::create(int numDisparities=0,int blockSize=9)
```

Комментарий исходника

```
@brief Creates StereoBM object

@param numDisparities the disparity search range. For each pixel algorithm will find the best
disparity from 0 (default minimum disparity) to numDisparities. The search range can then be
shifted by changing the minimum disparity.
@param blockSize the linear size of the blocks compared by the algorithm. The size should be odd
(as the block is centered at the current pixel). Larger block size implies smoother, though less
accurate disparity map. Smaller block size gives more detailed disparity map, but there is higher
chance for algorithm to find a wrong correspondence.

The function create StereoBM object. You can then call StereoBM::compute() to compute disparity for
a specific stereo pair.
```

<a id="sym-716456"></a>

## cv::stereo::StereoBinarySGBM::getPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 205 · prototype

```
int cv::stereo::StereoBinarySGBM::getPreFilterCap() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716457"></a>

## cv::stereo::StereoBinarySGBM::setPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 206 · prototype

```
void cv::stereo::StereoBinarySGBM::setPreFilterCap(int preFilterCap)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716458"></a>

## cv::stereo::StereoBinarySGBM::getUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 208 · prototype

```
int cv::stereo::StereoBinarySGBM::getUniquenessRatio() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716459"></a>

## cv::stereo::StereoBinarySGBM::setUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 209 · prototype

```
void cv::stereo::StereoBinarySGBM::setUniquenessRatio(int uniquenessRatio)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716460"></a>

## cv::stereo::StereoBinarySGBM::getP1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 211 · prototype

```
int cv::stereo::StereoBinarySGBM::getP1() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716461"></a>

## cv::stereo::StereoBinarySGBM::setP1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 212 · prototype

```
void cv::stereo::StereoBinarySGBM::setP1(int P1)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716462"></a>

## cv::stereo::StereoBinarySGBM::getP2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 214 · prototype

```
int cv::stereo::StereoBinarySGBM::getP2() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716463"></a>

## cv::stereo::StereoBinarySGBM::setP2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 215 · prototype

```
void cv::stereo::StereoBinarySGBM::setP2(int P2)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716464"></a>

## cv::stereo::StereoBinarySGBM::getMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 217 · prototype

```
int cv::stereo::StereoBinarySGBM::getMode() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716465"></a>

## cv::stereo::StereoBinarySGBM::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 218 · prototype

```
void cv::stereo::StereoBinarySGBM::setMode(int mode)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716466"></a>

## cv::stereo::StereoBinarySGBM::getSpekleRemovalTechnique

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 220 · prototype

```
int cv::stereo::StereoBinarySGBM::getSpekleRemovalTechnique() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716467"></a>

## cv::stereo::StereoBinarySGBM::setSpekleRemovalTechnique

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 221 · prototype

```
void cv::stereo::StereoBinarySGBM::setSpekleRemovalTechnique(int factor)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716468"></a>

## cv::stereo::StereoBinarySGBM::getBinaryKernelType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 223 · prototype

```
int cv::stereo::StereoBinarySGBM::getBinaryKernelType() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716469"></a>

## cv::stereo::StereoBinarySGBM::setBinaryKernelType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 224 · prototype

```
void cv::stereo::StereoBinarySGBM::setBinaryKernelType(int value)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716470"></a>

## cv::stereo::StereoBinarySGBM::getSubPixelInterpolationMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 226 · prototype

```
int cv::stereo::StereoBinarySGBM::getSubPixelInterpolationMethod() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716471"></a>

## cv::stereo::StereoBinarySGBM::setSubPixelInterpolationMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 227 · prototype

```
void cv::stereo::StereoBinarySGBM::setSubPixelInterpolationMethod(int value)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716472"></a>

## cv::stereo::StereoBinarySGBM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo.hpp, строка 266 · prototype

```
CV_EXPORTS Ptr<cv::stereo::StereoBinarySGBM> cv::stereo::StereoBinarySGBM::create(int minDisparity,int numDisparities,int blockSize,int P1=100,int P2=1000,int disp12MaxDiff=1,int preFilterCap=0,int uniquenessRatio=5,int speckleWindowSize=400,int speckleRange=200,int mode=StereoBinarySGBM::MODE_SGBM)
```

Комментарий исходника

```
@brief Creates StereoSGBM object

@param minDisparity Minimum possible disparity value. Normally, it is zero but sometimes
rectification algorithms can shift images, so this parameter needs to be adjusted accordingly.
@param numDisparities Maximum disparity minus minimum disparity. The value is always greater than
zero. In the current implementation, this parameter must be divisible by 16.
@param blockSize Matched block size. It must be an odd number \>=1 . Normally, it should be
somewhere in the 3..11 range.
@param P1 The first parameter controlling the disparity smoothness.This parameter is used for the case of slanted surfaces (not fronto parallel).
@param P2 The second parameter controlling the disparity smoothness.This parameter is used for "solving" the depth discontinuities problem.
The larger the values are, the smoother the disparity is. P1 is the penalty on the disparity change by plus or minus 1
between neighbor pixels. P2 is the penalty on the disparity change by more than 1 between neighbor
pixels. The algorithm requires P2 \> P1 . See stereo_match.cpp sample where some reasonably good
P1 and P2 values are shown (like 8\*number_of_image_channels\*SADWindowSize\*SADWindowSize and
32\*number_of_image_channels\*SADWindowSize\*SADWindowSize , respectively).
@param disp12MaxDiff Maximum allowed difference (in integer pixel units) in the left-right
disparity check. Set it to a non-positive value to disable the check.
@param preFilterCap Truncation value for the prefiltered image pixels. The algorithm first
computes x-derivative at each pixel and clips its value by [-preFilterCap, preFilterCap] interval.
The result values are passed to the Birchfield-Tomasi pixel cost function.
@param uniquenessRatio Margin in percentage by which the best (minimum) computed cost function
value should "win" the second best value to consider the found match correct. Normally, a value
within the 5-15 range is good enough.
@param speckleWindowSize Maximum size of smooth disparity regions to consider their noise speckles
and invalidate. Set it to 0 to disable speckle filtering. Otherwise, set it somewhere in the
50-200 range.
@param speckleRange Maximum disparity variation within each connected component. If you do speckle
filtering, set the parameter to a positive value, it will be implicitly multiplied by 16.
Normally, 1 or 2 is good enough.
@param mode Set it to StereoSGBM::MODE_HH to run the full-scale two-pass dynamic programming
algorithm. It will consume O(W\*H\*numDisparities) bytes, which is large for 640x480 stereo and
huge for HD-size pictures. By default, it is set to false .

The first constructor initializes StereoSGBM with all the default parameters. So, you only have to
set StereoSGBM::numDisparities at minimum. The second constructor enables you to set each parameter
to a custom value.
```

<a id="sym-716473"></a>

## cv::stereo::censusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 22 · prototype

```
CV_EXPORTS void cv::stereo::censusTransform(const Mat & image1,const Mat & image2,int kernelSize,Mat & dist1,Mat & dist2,const int type)
```

Комментарий исходника

```
Two variations of census applied on input images
Implementation of a census transform which is taking into account just the some pixels from the census kernel thus allowing for larger block sizes
```

<a id="sym-716474"></a>

## cv::stereo::censusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 24 · prototype

```
CV_EXPORTS void cv::stereo::censusTransform(const Mat & image1,int kernelSize,Mat & dist1,const int type)
```

Комментарий исходника

```
single image census transform
```

<a id="sym-716475"></a>

## cv::stereo::modifiedCensusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 29 · prototype

```
CV_EXPORTS void cv::stereo::modifiedCensusTransform(const Mat & img1,const Mat & img2,int kernelSize,Mat & dist1,Mat & dist2,const int type,int t=0,const Mat & integralImage1=Mat (),const Mat & integralImage2=Mat ())
```

Комментарий исходника

```
STANDARD_MCT - Modified census which is memorizing for each pixel 2 bits and includes a tolerance to the pixel comparison
MCT_MEAN_VARIATION - Implementation of a modified census transform which is also taking into account the variation to the mean of the window not just the center pixel
```

<a id="sym-716476"></a>

## cv::stereo::modifiedCensusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 31 · prototype

```
CV_EXPORTS void cv::stereo::modifiedCensusTransform(const Mat & img1,int kernelSize,Mat & dist,const int type,int t=0,const Mat & integralImage=Mat ())
```

Комментарий исходника

```
single version of modified census transform descriptor
```

<a id="sym-716477"></a>

## cv::stereo::symetricCensusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 35 · prototype

```
CV_EXPORTS void cv::stereo::symetricCensusTransform(const Mat & img1,const Mat & img2,int kernelSize,Mat & dist1,Mat & dist2,const int type)
```

Комментарий исходника

```
The classical center symetric census
A modified version of cs census which is comparing a pixel with its correspondent after the center
```

<a id="sym-716478"></a>

## cv::stereo::symetricCensusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 37 · prototype

```
CV_EXPORTS void cv::stereo::symetricCensusTransform(const Mat & img1,int kernelSize,Mat & dist1,const int type)
```

Комментарий исходника

```
single version of census transform
```

<a id="sym-716479"></a>

## cv::stereo::starCensusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 39 · prototype

```
CV_EXPORTS void cv::stereo::starCensusTransform(const Mat & img1,const Mat & img2,int kernelSize,Mat & dist1,Mat & dist2)
```

Комментарий исходника

```
in a 9x9 kernel only certain positions are choosen
```

<a id="sym-716480"></a>

## cv::stereo::starCensusTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/descriptor.hpp, строка 41 · prototype

```
CV_EXPORTS void cv::stereo::starCensusTransform(const Mat & img1,int kernelSize,Mat & dist)
```

Комментарий исходника

```
single image version of star kernel
```

<a id="sym-716481"></a>

## cv::stereo::Matching::minim

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 69 · function

```
int cv::stereo::Matching::minim(short * c,int iwpj,int widthDisp,const double confidence,const int search_region)
```

AST · строки 69–103

```
71 Объявляет — double mini, mini2, mini3;
72 Записывает в mini значение mini2 = mini3 = DBL_MAX
73 Объявляет — int index = 0;
74 Объявляет — int iw = iwpj;
75 Объявляет — int widthDisp2;
76 Записывает в widthDisp2 значение widthDisp
77 Обновляет widthDisp операцией -= с 1
78 Цикл — for (int i = 0; i <= widthDisp; i++)
80   Если (c[(iw + i * search_region) * widthDisp2 + i] < mini)
82     Записывает в mini3 значение mini2
83     Записывает в mini2 значение mini
84     Записывает в mini значение c[(iw + i * search_region) * widthDisp2 + i]
85     Записывает в index значение i
87   Иначе
87     Если (c[(iw + i * search_region) * widthDisp2 + i] < mini2)
89       Записывает в mini3 значение mini2
90       Записывает в mini2 значение c[(iw + i * search_region) * widthDisp2 + i]
92     Иначе
92       Если (c[(iw + i * search_region) * widthDisp2 + i] < mini3)
94         Записывает в mini3 значение c[(iw + i * search_region) * widthDisp2 + i]
97 Если (mini != 0)
99   Если (mini3 / mini <= confidence)
100     Возвращает index
102 Возвращает -1
```

<a id="sym-716482"></a>

## cv::stereo::Matching::symetricVInterpolation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 106 · function

```
double cv::stereo::Matching::symetricVInterpolation(short * c,int iwjp,int widthDisp,int winDisp,const int search_region)
```

AST · строки 106–130

```
108 Если (winDisp == 0 || winDisp == widthDisp - 1)
109   Возвращает winDisp
110 Объявляет — double m2m1, m3m1, m3, m2, m1;
111 Записывает в m2 значение c[(iwjp + (winDisp - 1) * search_region) * widthDisp + winDisp - 1]
112 Записывает в m3 значение c[(iwjp + (winDisp + 1) * search_region)* widthDisp + winDisp + 1]
113 Записывает в m1 значение c[(iwjp + winDisp * search_region) * widthDisp + winDisp]
114 Записывает в m2m1 значение m2 - m1
115 Записывает в m3m1 значение m3 - m1
116 Если (m2m1 == 0 || m3m1 == 0)
116   Возвращает winDisp
117 Объявляет — double p;
118 Записывает в p значение 0
119 Если (m2 > m3)
121   Записывает в p значение (0.5 - 0.25 * ((m3m1 * m3m1) / (m2m1 * m2m1) + (m3m1 / m2m1)))
123 Иначе
125   Записывает в p значение -1 * (0.5 - 0.25 * ((m2m1 * m2m1) / (m3m1 * m3m1) + (m2m1 / m3m1)))
127 Если (p >= -0.5 && p <= 0.5)
128   Записывает в p значение winDisp + p
129 Возвращает p
```

<a id="sym-716483"></a>

## cv::stereo::Matching::hammingLut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 132 · function

```
void cv::stereo::Matching::hammingLut()
```

AST · строки 132–146

```
134 Цикл — for (int i = 0; i <= 65536; i++)
136   Объявляет — int dist = 0;
137   Объявляет — int j = i;
139   Цикл с условием — while (j)
141     Записывает в dist значение dist + 1
142     Записывает в j значение j & (j - 1)
144   Записывает в hamLut[i] значение dist
```

<a id="sym-716484"></a>

## cv::stereo::Matching::hammingDistance::hammingDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 157 · function

```
cv::stereo::Matching::hammingDistance::hammingDistance(const Mat & leftImage,const Mat & rightImage,short * cost,int maxDisp,int kerSize,int * hammingLUT)
```

AST · строки 157–158

```
157 Инициализирует — : left((int *)leftImage.data), right((int *)rightImage.data), c(cost), v(maxDisp),kernelSize(kerSize),width(leftImage.cols), MASK(65535), hammLut(hammingLUT)
158 Пустое тело функции.
```

<a id="sym-716485"></a>

## cv::stereo::Matching::hammingDistance::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 159 · function

```
void cv::stereo::Matching::hammingDistance::operator ()(const cv::Range & r) const
```

AST с фрагментами · строки 159–186

```
160 Цикл — for (int i = r.start; i <= r.end ; i++)
162   Объявляет — int iw = i * width;
163   Цикл — for (int j = kernelSize; j < width - kernelSize; j++)
165     Объявляет — int j2;
166     Объявляет — int xorul;
167     Объявляет — int iwj;
168     Записывает в iwj значение iw + j
169     Цикл — for (int d = 0; d <= v; d++)
171       Записывает в j2 значение (0 > j - d) ? (0) : (j - d)
172       Записывает в xorul значение left[(iwj)] ^ right[(iw + j2)]
173       Ветка препроцессора — #if CV_POPCNT
174         Если (checkHardwareSupport(CV_CPU_POPCNT))
176           Записывает в c[(iwj)* (v + 1) + d] значение (short)_mm_popcnt_u32(xorul)
178         Фрагмент с неоднозначным синтаксисом — else
181       Записывает в c[(iwj)* (v + 1) + d] значение (short)(hammLut[xorul & MASK] + hammLut[(xorul >> 16) & MASK])
```

<a id="sym-716486"></a>

## cv::stereo::Matching::agregateCost::agregateCost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 196 · function

```
cv::stereo::Matching::agregateCost::agregateCost(const Mat & partialSums,int windowSize,int maxDispa,Mat & cost)
```

AST · строки 196–204

```
198 Записывает в win значение windowSize / 2
199 Записывает в c значение (short *)cost.data
200 Записывает в maxDisp значение maxDispa
201 Записывает в width значение cost.cols / ( maxDisp + 1) - 1
202 Записывает в height значение cost.rows - 1
203 Записывает в parSum значение (short *)partialSums.data
```

<a id="sym-716487"></a>

## cv::stereo::Matching::agregateCost::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 205 · function

```
void cv::stereo::Matching::agregateCost::operator ()(const cv::Range & r) const
```

AST · строки 205–223

```
206 Цикл — for (int i = r.start; i <= r.end; i++)
208   Объявляет — int iwi = (i - 1) * width;
209   Цикл — for (int j = win + 1; j <= width - win - 1; j++)
211     Объявляет — int w1 = ((i + win + 1) * width + j + win) * (maxDisp + 1);
212     Объявляет — int w2 = ((i - win) * width + j - win - 1) * (maxDisp + 1);
213     Объявляет — int w3 = ((i + win + 1) * width + j - win - 1) * (maxDisp + 1);
214     Объявляет — int w4 = ((i - win) * width + j + win) * (maxDisp + 1);
215     Объявляет — int w = (iwi + j - 1) * (maxDisp + 1);
216     Цикл — for (int d = 0; d <= maxDisp; d++)
218       Записывает в c[w + d] значение parSum[w1 + d] + parSum[w2 + d] - parSum[w3 + d] - parSum[w4 + d]
```

<a id="sym-716488"></a>

## cv::stereo::Matching::makeMap::makeMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 236 · function

```
cv::stereo::Matching::makeMap::makeMap(const Mat & costVolume,int threshold,int maxDisp,double confidence,int scale,Mat & mapFinal)
```

AST · строки 236–245

```
238 Записывает в c значение (short *)costVolume.data
239 Записывает в map значение mapFinal.data
240 Записывает в disparity значение maxDisp
241 Записывает в width значение costVolume.cols / ( disparity + 1) - 1
242 Записывает в th значение threshold
243 Записывает в scallingFact значение scale
244 Записывает в confCheck значение confidence
```

<a id="sym-716489"></a>

## cv::stereo::Matching::makeMap::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 246 · function

```
void cv::stereo::Matching::makeMap::operator ()(const cv::Range & r) const
```

AST · строки 246–285

```
247 Цикл — for (int i = r.start; i <= r.end ; i++)
249   Объявляет — int lr;
250   Объявляет — int v = -1;
251   Объявляет — double p1, p2;
252   Объявляет — int iw = i * width;
253   Цикл — for (int j = 0; j < width; j++)
255     Записывает в lr значение Matching:: minim(c, iw + j, disparity + 1, confCheck,CV_VERTICAL_SEARCH)
256     Если (lr != -1)
258       Записывает в v значение Matching::minim(c, iw + j - lr, disparity + 1, confCheck,CV_DIAGONAL_SEARCH)
259       Если (v != -1)
261         Записывает в p1 значение Matching::symetricVInterpolation(c, iw + j - lr, disparity + 1, v,CV_DIAGONAL_SEARCH)
262         Записывает в p2 значение Matching::symetricVInterpolation(c, iw + j, disparity + 1, lr,CV_VERTICAL_SEARCH)
263         Если (abs(p1 - p2) <= th)
264           Записывает в map[iw + j] значение (uint8_t)((p2)* scallingFact)
265         Иначе
267           Записывает в map[iw + j] значение 0
270       Иначе
272         Если (width - j <= disparity)
274           Записывает в p2 значение Matching::symetricVInterpolation(c, iw + j, disparity + 1, lr,CV_VERTICAL_SEARCH)
275           Записывает в map[iw + j] значение (uint8_t)(p2* scallingFact)
279     Иначе
281       Записывает в map[iw + j] значение 0
```

<a id="sym-716490"></a>

## cv::stereo::Matching::Median1x9::Median1x9

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 296 · function

```
cv::stereo::Matching::Median1x9::Median1x9(const Mat & originalImage,Mat & filteredImage)
```

AST · строки 296–302

```
298 Записывает в original значение (T *)originalImage.data
299 Записывает в filtered значение (T *)filteredImage.data
300 Записывает в height значение originalImage.rows
301 Записывает в width значение originalImage.cols
```

<a id="sym-716491"></a>

## cv::stereo::Matching::Median1x9::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 303 · function

```
void cv::stereo::Matching::Median1x9::operator ()(const cv::Range & r) const
```

AST · строки 303–325

```
304 Цикл — for (int m = r.start; m <= r.end; m++)
306   Цикл — for (int n = 4; n < width - 4; ++n)
308     Объявляет — int k = 0;
309     Объявляет — T window[9];
310     Цикл — for (int i = n - 4; i <= n + 4; ++i)
311       Записывает в window[k++] значение original[m * width + i]
312     Цикл — for (int j = 0; j < 5; ++j)
314       Объявляет — int min = j;
315       Цикл — for (int l = j + 1; l < 9; ++l)
316         Если (window[l] < window[min])
317           Записывает в min значение l
318       Объявляет — const T temp = window[j];
319       Записывает в window[j] значение window[min]
320       Записывает в window[min] значение temp
322     Записывает в filtered[m * width + n] значение window[4]
```

<a id="sym-716492"></a>

## cv::stereo::Matching::Median9x1::Median9x1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 336 · function

```
cv::stereo::Matching::Median9x1::Median9x1(const Mat & originalImage,Mat & filteredImage)
```

AST · строки 336–342

```
338 Записывает в original значение (T *)originalImage.data
339 Записывает в filtered значение (T *)filteredImage.data
340 Записывает в height значение originalImage.rows
341 Записывает в width значение originalImage.cols
```

<a id="sym-716493"></a>

## cv::stereo::Matching::Median9x1::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 343 · function

```
void cv::stereo::Matching::Median9x1::operator ()(const Range & r) const
```

AST · строки 343–365

```
344 Цикл — for (int n = r.start; n <= r.end; ++n)
346   Цикл — for (int m = 4; m < height - 4; ++m)
348     Объявляет — int k = 0;
349     Объявляет — T window[9];
350     Цикл — for (int i = m - 4; i <= m + 4; ++i)
351       Записывает в window[k++] значение original[i * width + n]
352     Цикл — for (int j = 0; j < 5; j++)
354       Объявляет — int min = j;
355       Цикл — for (int l = j + 1; l < 9; ++l)
356         Если (window[l] < window[min])
357           Записывает в min значение l
358       Объявляет — const T temp = window[j];
359       Записывает в window[j] значение window[min]
360       Записывает в window[min] значение temp
362     Записывает в filtered[m * width + n] значение window[4]
```

<a id="sym-716494"></a>

## cv::stereo::Matching::setMaxDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 377 · function

```
void cv::stereo::Matching::setMaxDisparity(int val)
```

AST · строки 377–381

```
379 Вызывает CV_Assert(val > 10)
380 Записывает в this->maxDisparity значение val
```

<a id="sym-716495"></a>

## cv::stereo::Matching::getMaxDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 383 · function

```
int cv::stereo::Matching::getMaxDisparity()
```

AST · строки 383–386

```
385 Возвращает this->maxDisparity
```

<a id="sym-716496"></a>

## cv::stereo::Matching::setScallingFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 388 · function

```
void cv::stereo::Matching::setScallingFactor(int val)
```

AST · строки 388–392

```
390 Вызывает CV_Assert(val > 0)
391 Записывает в this->scallingFactor значение val
```

<a id="sym-716497"></a>

## cv::stereo::Matching::getScallingFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 394 · function

```
int cv::stereo::Matching::getScallingFactor()
```

AST · строки 394–397

```
396 Возвращает scallingFactor
```

<a id="sym-716498"></a>

## cv::stereo::Matching::setConfidence

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 399 · function

```
void cv::stereo::Matching::setConfidence(double val)
```

AST · строки 399–403

```
401 Вызывает CV_Assert(val >= 1)
402 Записывает в this->confidenceCheck значение val
```

<a id="sym-716499"></a>

## cv::stereo::Matching::getConfidence

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 405 · function

```
double cv::stereo::Matching::getConfidence()
```

AST · строки 405–408

```
407 Возвращает confidenceCheck
```

<a id="sym-716500"></a>

## cv::stereo::Matching::hammingDistanceBlockMatching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 412 · function

```
void cv::stereo::Matching::hammingDistanceBlockMatching(const Mat & leftImage,const Mat & rightImage,Mat & cost,const int kernelSize=9)
```

AST · строки 412–422

```
414 Вызывает CV_Assert(leftImage.cols == rightImage.cols)
415 Вызывает CV_Assert(leftImage.rows == rightImage.rows)
416 Вызывает CV_Assert(kernelSize % 2 != 0)
417 Вызывает CV_Assert(cost.rows == leftImage.rows)
418 Вызывает CV_Assert(cost.cols / (maxDisparity + 1) == leftImage.cols)
419 Объявляет — short *c = (short *)cost.data;
420 Вызывает memset(c, 0, sizeof(c[0]) * leftImage.cols * leftImage.rows * (maxDisparity + 1))
421 Вызывает parallel_for_(cv::Range(kernelSize / 2,leftImage.rows - kernelSize / 2), hammingDistance(leftImage,rightImage,(short *)cost.data,maxDisparity,kernelSize / 2,hamLut))
```

<a id="sym-716501"></a>

## cv::stereo::Matching::costGathering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 424 · function

```
void cv::stereo::Matching::costGathering(const Mat & hammingDistanceCost,Mat & cost)
```

AST · строки 424–461

```
426 Вызывает CV_Assert(hammingDistanceCost.type() == CV_16S)
427 Вызывает CV_Assert(cost.type() == CV_16S)
428 Объявляет — int maxDisp = maxDisparity;
429 Объявляет — int width = cost.cols / ( maxDisp + 1) - 1;
430 Объявляет — int height = cost.rows - 1;
431 Объявляет — short *c = (short *)cost.data;
432 Объявляет — short *ham = (short *)hammingDistanceCost.data;
433 Вызывает memset(c, 0, sizeof(c[0]) * (width + 1) * (height + 1) * (maxDisp + 1))
434 Цикл — for (int i = 1; i <= height; i++)
436   Объявляет — int iw = i * width;
437   Объявляет — int iwi = (i - 1) * width;
438   Цикл — for (int j = 1; j <= width; j++)
440     Объявляет — int iwj = (iw + j) * (maxDisp + 1);
441     Объявляет — int iwjmu = (iw + j - 1) * (maxDisp + 1);
442     Объявляет — int iwijmu = (iwi + j - 1) * (maxDisp + 1);
443     Цикл — for (int d = 0; d <= maxDisp; d++)
445       Записывает в c[iwj + d] значение ham[iwijmu + d] + c[iwjmu + d]
449 Цикл — for (int i = 1; i <= height; i++)
451   Цикл — for (int j = 1; j <= width; j++)
453     Объявляет — int iwj = (i * width + j) * (maxDisp + 1);
454     Объявляет — int iwjmu = ((i - 1) * width + j) * (maxDisp + 1);
455     Цикл — for (int d = 0; d <= maxDisp; d++)
457       Обновляет c[iwj + d] операцией += с c[iwjmu + d]
```

<a id="sym-716502"></a>

## cv::stereo::Matching::blockAgregation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 463 · function

```
void cv::stereo::Matching::blockAgregation(const Mat & partialSums,int windowSize,Mat & cost)
```

AST · строки 463–475

```
465 Вызывает CV_Assert(windowSize % 2 != 0)
466 Вызывает CV_Assert(partialSums.rows == cost.rows)
467 Вызывает CV_Assert(partialSums.cols == cost.cols)
468 Объявляет — int win = windowSize / 2;
469 Объявляет — short *c = (short *)cost.data;
470 Объявляет — int maxDisp = maxDisparity;
471 Объявляет — int width = cost.cols / ( maxDisp + 1) - 1;
472 Объявляет — int height = cost.rows - 1;
473 Вызывает memset(c, 0, sizeof(c[0]) * width * height * (maxDisp + 1))
474 Вызывает parallel_for_(cv::Range(win + 1,height - win - 1), agregateCost(partialSums,windowSize,maxDisp,cost))
```

<a id="sym-716503"></a>

## cv::stereo::Matching::smallRegionRemoval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 478 · function

```
void cv::stereo::Matching::smallRegionRemoval(const Mat & currentMap,int t,Mat & out)
```

AST · строки 478–559

```
480 Вызывает CV_Assert(currentMap.cols == out.cols)
481 Вызывает CV_Assert(currentMap.rows == out.rows)
482 Вызывает CV_Assert(t >= 0)
483 Объявляет — int *pus = (int *)puss.data;
484 Объявляет — int *specklePointX = (int *)speckleX.data;
485 Объявляет — int *specklePointY = (int *)speckleY.data;
486 Вызывает memset(pus, 0, previous_size * sizeof(pus[0]))
487 Объявляет — T *map = (T *)currentMap.data;
488 Объявляет — T *outputMap = (T *)out.data;
489 Объявляет — int height = currentMap.rows;
490 Объявляет — int width = currentMap.cols;
491 Объявляет — T k = 1;
492 Объявляет — int st, dr;
493 Объявляет — int di[] = { -1, -1, -1, 0, 1, 1, 1, 0 }, dj[] = { -1, 0, 1, 1, 1, 0, -1, -1 };
495 Объявляет — int speckle_size = 0;
496 Записывает в st значение 0
497 Записывает в dr значение 0
498 Цикл — for (int i = 1; i < height - 1; i++)
500   Объявляет — int iw = i * width;
501   Цикл — for (int j = 1; j < width - 1; j++)
503     Если (map[iw + j] != 0)
505       Записывает в outputMap[iw + j] значение map[iw + j]
507     Иначе
507       Если (map[iw + j] == 0)
509         Объявляет — T nr = 1;
510         Объявляет — T avg = 0;
511         Записывает в speckle_size значение dr
512         Записывает в specklePointX[dr] значение i
513         Записывает в specklePointY[dr] значение j
514         Записывает в pus[i * width + j] значение 1
515         Операция — dr++
516         Записывает в map[iw + j] значение k
517         Цикл с условием — while (st < dr)
519           Объявляет — int ii = specklePointX[st];
520           Объявляет — int jj = specklePointY[st];
522           Цикл — for (int d = 0; d < 8; d++)
524             Если (ii + di[d] >= 0 && ii + di[d] < height && jj + dj[d] >= 0 && jj + dj[d] < width && pus[(ii + di[d]) * width + jj + dj[d]] == 0)
527               Объявляет — T val = map[(ii + di[d]) * width + jj + dj[d]];
528               Если (val == 0)
530                 Записывает в map[(ii + di[d]) * width + jj + dj[d]] значение k
531                 Записывает в specklePointX[dr] значение (ii + di[d])
532                 Записывает в specklePointY[dr] значение (jj + dj[d])
533                 Операция — dr++
534                 Записывает в pus[(ii + di[d]) * width + jj + dj[d]] значение 1
536               Иначе
536                 Если (val >= 1 && val < 250)
538                   Обновляет avg операцией += с val
539                   Операция — nr++
543           Операция — st++
545         Если (st - speckle_size <= t)
547           Объявляет — T fillValue = (T)(avg / nr);
548           Цикл с условием — while (speckle_size < st)
550             Объявляет — int ii = specklePointX[speckle_size];
551             Объявляет — int jj = specklePointY[speckle_size];
552             Записывает в outputMap[ii * width + jj] значение fillValue
553             Операция — speckle_size++
```

<a id="sym-716504"></a>

## cv::stereo::Matching::dispartyMapFormation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 568 · function

```
void cv::stereo::Matching::dispartyMapFormation(const Mat & costVolume,Mat & mapFinal,int th)
```

AST · строки 568–576

```
570 Объявляет — uint8_t *map = mapFinal.data;
571 Объявляет — int disparity = maxDisparity;
572 Объявляет — int width = costVolume.cols / ( disparity + 1) - 1;
573 Объявляет — int height = costVolume.rows - 1;
574 Вызывает memset(map, 0, sizeof(map[0]) * width * height)
575 Вызывает parallel_for_(Range(0,height - 1), makeMap(costVolume,th,disparity,confidenceCheck,scallingFactor,mapFinal))
```

<a id="sym-716505"></a>

## cv::stereo::Matching::Median1x9Filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 581 · function

```
void cv::stereo::Matching::Median1x9Filter(const Mat & originalImage,Mat & filteredImage)
```

AST · строки 581–586

```
583 Вызывает CV_Assert(originalImage.rows == filteredImage.rows)
584 Вызывает CV_Assert(originalImage.cols == filteredImage.cols)
585 Вызывает parallel_for_(Range(1,originalImage.rows - 2), Median1x9<T>(originalImage,filteredImage))
```

<a id="sym-716506"></a>

## cv::stereo::Matching::Median9x1Filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 589 · function

```
void cv::stereo::Matching::Median9x1Filter(const Mat & originalImage,Mat & filteredImage)
```

AST · строки 589–594

```
591 Вызывает CV_Assert(originalImage.cols == filteredImage.cols)
592 Вызывает CV_Assert(originalImage.cols == filteredImage.cols)
593 Вызывает parallel_for_(Range(1,originalImage.cols - 2), Median9x1<T>(originalImage,filteredImage))
```

<a id="sym-716507"></a>

## cv::stereo::Matching::Matching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 597 · function

```
cv::stereo::Matching::Matching(void)
```

Передаёт управление hammingLut без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 597–600

```
599 Вызывает hammingLut()
```

<a id="sym-716508"></a>

## cv::stereo::Matching::~Matching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 601 · function

```
cv::stereo::Matching::~Matching(void)
```

AST · строки 601–603

```
602 Пустое тело функции.
```

<a id="sym-716509"></a>

## cv::stereo::Matching::Matching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/matching.hpp, строка 607 · function

```
cv::stereo::Matching::Matching(int maxDisp,int scalling=4,int confidence=6)
```

AST · строки 607–617

```
610 Вызывает setMaxDisparity(maxDisp)
612 Вызывает setScallingFactor(scalling)
614 Вызывает setConfidence(confidence)
616 Вызывает hammingLut()
```

<a id="sym-716510"></a>

## cv::stereo::MatchQuasiDense::MatchQuasiDense

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 33 · function

```
CV_WRAP cv::stereo::MatchQuasiDense::MatchQuasiDense()
```

Выполняет присваивание corr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в corr значение 0
```

<a id="sym-716511"></a>

## cv::stereo::QuasiDenseStereo::~QuasiDenseStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 102 · prototype

```
CV_WRAP cv::stereo::QuasiDenseStereo::~QuasiDenseStereo()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716512"></a>

## cv::stereo::QuasiDenseStereo::loadParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 118 · prototype

```
CV_WRAP int cv::stereo::QuasiDenseStereo::loadParameters(cv::String filepath)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716513"></a>

## cv::stereo::QuasiDenseStereo::saveParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 129 · prototype

```
CV_WRAP int cv::stereo::QuasiDenseStereo::saveParameters(cv::String filepath)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716514"></a>

## cv::stereo::QuasiDenseStereo::getSparseMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 138 · prototype

```
CV_WRAP void cv::stereo::QuasiDenseStereo::getSparseMatches(CV_OUT std::vector<MatchQuasiDense> & sMatches)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716515"></a>

## cv::stereo::QuasiDenseStereo::getDenseMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 147 · prototype

```
CV_WRAP void cv::stereo::QuasiDenseStereo::getDenseMatches(CV_OUT std::vector<MatchQuasiDense> & denseMatches)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716516"></a>

## cv::stereo::QuasiDenseStereo::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 163 · prototype

```
CV_WRAP void cv::stereo::QuasiDenseStereo::process(const cv::Mat & imgLeft,const cv::Mat & imgRight)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716517"></a>

## cv::stereo::QuasiDenseStereo::getMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 174 · prototype

```
CV_WRAP cv::Point2f cv::stereo::QuasiDenseStereo::getMatch(const int x,const int y)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716518"></a>

## cv::stereo::QuasiDenseStereo::getDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 184 · prototype

```
CV_WRAP cv::Mat cv::stereo::QuasiDenseStereo::getDisparity()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716519"></a>

## cv::stereo::QuasiDenseStereo::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stereo/quasi_dense_stereo.hpp, строка 187 · prototype

```
CV_WRAP cv::Ptr<QuasiDenseStereo> cv::stereo::QuasiDenseStereo::create(cv::Size monoImgSize,cv::String paramFilepath=cv::String ())
```

Реализация для этой записи пока не установлена.

<a id="sym-716520"></a>

## cv::Stitcher::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 184 · prototype

```
CV_WRAP Ptr<Stitcher> cv::Stitcher::create(Mode mode=Stitcher::PANORAMA)
```

Комментарий исходника

```
@brief Creates a Stitcher configured in one of the stitching modes.

@param mode Scenario for stitcher operation. This is usually determined by source of images
to stitch and their transformation. Default parameters will be chosen for operation in given
scenario.
@return Stitcher class instance.
```

<a id="sym-716521"></a>

## cv::Stitcher::registrationResol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 186 · function

```
CV_WRAP double cv::Stitcher::registrationResol() const
```

AST · строки 186–186

```
186 Возвращает registr_resol_
```

<a id="sym-716522"></a>

## cv::Stitcher::setRegistrationResol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 187 · function

```
CV_WRAP void cv::Stitcher::setRegistrationResol(double resol_mpx)
```

Выполняет присваивание registr_resol_ из resol_mpx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–187

```
187 Записывает в registr_resol_ значение resol_mpx
```

<a id="sym-716523"></a>

## cv::Stitcher::seamEstimationResol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 189 · function

```
CV_WRAP double cv::Stitcher::seamEstimationResol() const
```

AST · строки 189–189

```
189 Возвращает seam_est_resol_
```

<a id="sym-716524"></a>

## cv::Stitcher::setSeamEstimationResol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 190 · function

```
CV_WRAP void cv::Stitcher::setSeamEstimationResol(double resol_mpx)
```

Выполняет присваивание seam_est_resol_ из resol_mpx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в seam_est_resol_ значение resol_mpx
```

<a id="sym-716525"></a>

## cv::Stitcher::compositingResol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 192 · function

```
CV_WRAP double cv::Stitcher::compositingResol() const
```

AST · строки 192–192

```
192 Возвращает compose_resol_
```

<a id="sym-716526"></a>

## cv::Stitcher::setCompositingResol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 193 · function

```
CV_WRAP void cv::Stitcher::setCompositingResol(double resol_mpx)
```

Выполняет присваивание compose_resol_ из resol_mpx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в compose_resol_ значение resol_mpx
```

<a id="sym-716527"></a>

## cv::Stitcher::panoConfidenceThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 195 · function

```
CV_WRAP double cv::Stitcher::panoConfidenceThresh() const
```

AST · строки 195–195

```
195 Возвращает conf_thresh_
```

<a id="sym-716528"></a>

## cv::Stitcher::setPanoConfidenceThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 196 · function

```
CV_WRAP void cv::Stitcher::setPanoConfidenceThresh(double conf_thresh)
```

Выполняет присваивание conf_thresh_ из conf_thresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в conf_thresh_ значение conf_thresh
```

<a id="sym-716529"></a>

## cv::Stitcher::waveCorrection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 198 · function

```
CV_WRAP bool cv::Stitcher::waveCorrection() const
```

AST · строки 198–198

```
198 Возвращает do_wave_correct_
```

<a id="sym-716530"></a>

## cv::Stitcher::setWaveCorrection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 199 · function

```
CV_WRAP void cv::Stitcher::setWaveCorrection(bool flag)
```

Выполняет присваивание do_wave_correct_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–199

```
199 Записывает в do_wave_correct_ значение flag
```

<a id="sym-716531"></a>

## cv::Stitcher::interpolationFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 201 · function

```
CV_WRAP InterpolationFlags cv::Stitcher::interpolationFlags() const
```

AST · строки 201–201

```
201 Возвращает interp_flags_
```

<a id="sym-716532"></a>

## cv::Stitcher::setInterpolationFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 202 · function

```
CV_WRAP void cv::Stitcher::setInterpolationFlags(InterpolationFlags interp_flags)
```

Выполняет присваивание interp_flags_ из interp_flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в interp_flags_ значение interp_flags
```

<a id="sym-716533"></a>

## cv::Stitcher::waveCorrectKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 204 · function

```
detail::WaveCorrectKind cv::Stitcher::waveCorrectKind() const
```

AST · строки 204–204

```
204 Возвращает wave_correct_kind_
```

<a id="sym-716534"></a>

## cv::Stitcher::setWaveCorrectKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 205 · function

```
void cv::Stitcher::setWaveCorrectKind(detail::WaveCorrectKind kind)
```

Выполняет присваивание wave_correct_kind_ из kind. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–205

```
205 Записывает в wave_correct_kind_ значение kind
```

<a id="sym-716535"></a>

## cv::Stitcher::featuresFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 207 · function

```
Ptr<Feature2D> cv::Stitcher::featuresFinder()
```

AST · строки 207–207

```
207 Возвращает features_finder_
```

<a id="sym-716536"></a>

## cv::Stitcher::featuresFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 208 · function

```
const Ptr<Feature2D> cv::Stitcher::featuresFinder() const
```

AST · строки 208–208

```
208 Возвращает features_finder_
```

<a id="sym-716537"></a>

## cv::Stitcher::setFeaturesFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 209 · function

```
void cv::Stitcher::setFeaturesFinder(Ptr<Feature2D> features_finder)
```

Выполняет присваивание features_finder_ из features_finder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–210

```
210 Записывает в features_finder_ значение features_finder
```

<a id="sym-716538"></a>

## cv::Stitcher::featuresMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 212 · function

```
Ptr<detail::FeaturesMatcher> cv::Stitcher::featuresMatcher()
```

AST · строки 212–212

```
212 Возвращает features_matcher_
```

<a id="sym-716539"></a>

## cv::Stitcher::featuresMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 213 · function

```
const Ptr<detail::FeaturesMatcher> cv::Stitcher::featuresMatcher() const
```

AST · строки 213–213

```
213 Возвращает features_matcher_
```

<a id="sym-716540"></a>

## cv::Stitcher::setFeaturesMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 214 · function

```
void cv::Stitcher::setFeaturesMatcher(Ptr<detail::FeaturesMatcher> features_matcher)
```

Выполняет присваивание features_matcher_ из features_matcher. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–215

```
215 Записывает в features_matcher_ значение features_matcher
```

<a id="sym-716541"></a>

## cv::Stitcher::matchingMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 217 · function

```
const cv::UMat & cv::Stitcher::matchingMask() const
```

Границы Ctags · строки 217–217

```
217 Возвращает matching_mask_
```

<a id="sym-716542"></a>

## cv::Stitcher::setMatchingMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 218 · function

```
void cv::Stitcher::setMatchingMask(const cv::UMat & mask)
```

AST · строки 218–222

```
220 Вызывает CV_Assert(mask.type() == CV_8U && mask.cols == mask.rows)
221 Записывает в matching_mask_ значение mask.clone()
```

<a id="sym-716543"></a>

## cv::Stitcher::bundleAdjuster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 224 · function

```
Ptr<detail::BundleAdjusterBase> cv::Stitcher::bundleAdjuster()
```

AST · строки 224–224

```
224 Возвращает bundle_adjuster_
```

<a id="sym-716544"></a>

## cv::Stitcher::bundleAdjuster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 225 · function

```
const Ptr<detail::BundleAdjusterBase> cv::Stitcher::bundleAdjuster() const
```

AST · строки 225–225

```
225 Возвращает bundle_adjuster_
```

<a id="sym-716545"></a>

## cv::Stitcher::setBundleAdjuster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 226 · function

```
void cv::Stitcher::setBundleAdjuster(Ptr<detail::BundleAdjusterBase> bundle_adjuster)
```

Выполняет присваивание bundle_adjuster_ из bundle_adjuster. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–227

```
227 Записывает в bundle_adjuster_ значение bundle_adjuster
```

<a id="sym-716546"></a>

## cv::Stitcher::estimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 229 · function

```
Ptr<detail::Estimator> cv::Stitcher::estimator()
```

AST · строки 229–229

```
229 Возвращает estimator_
```

<a id="sym-716547"></a>

## cv::Stitcher::estimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 230 · function

```
const Ptr<detail::Estimator> cv::Stitcher::estimator() const
```

AST · строки 230–230

```
230 Возвращает estimator_
```

<a id="sym-716548"></a>

## cv::Stitcher::setEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 231 · function

```
void cv::Stitcher::setEstimator(Ptr<detail::Estimator> estimator)
```

Выполняет присваивание estimator_ из estimator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–232

```
232 Записывает в estimator_ значение estimator
```

<a id="sym-716549"></a>

## cv::Stitcher::warper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 234 · function

```
Ptr<WarperCreator> cv::Stitcher::warper()
```

AST · строки 234–234

```
234 Возвращает warper_
```

<a id="sym-716550"></a>

## cv::Stitcher::warper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 235 · function

```
const Ptr<WarperCreator> cv::Stitcher::warper() const
```

AST · строки 235–235

```
235 Возвращает warper_
```

<a id="sym-716551"></a>

## cv::Stitcher::setWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 236 · function

```
void cv::Stitcher::setWarper(Ptr<WarperCreator> creator)
```

Выполняет присваивание warper_ из creator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–236

```
236 Записывает в warper_ значение creator
```

<a id="sym-716552"></a>

## cv::Stitcher::exposureCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 238 · function

```
Ptr<detail::ExposureCompensator> cv::Stitcher::exposureCompensator()
```

AST · строки 238–238

```
238 Возвращает exposure_comp_
```

<a id="sym-716553"></a>

## cv::Stitcher::exposureCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 239 · function

```
const Ptr<detail::ExposureCompensator> cv::Stitcher::exposureCompensator() const
```

AST · строки 239–239

```
239 Возвращает exposure_comp_
```

<a id="sym-716554"></a>

## cv::Stitcher::setExposureCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 240 · function

```
void cv::Stitcher::setExposureCompensator(Ptr<detail::ExposureCompensator> exposure_comp)
```

Выполняет присваивание exposure_comp_ из exposure_comp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–241

```
241 Записывает в exposure_comp_ значение exposure_comp
```

<a id="sym-716555"></a>

## cv::Stitcher::seamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 243 · function

```
Ptr<detail::SeamFinder> cv::Stitcher::seamFinder()
```

AST · строки 243–243

```
243 Возвращает seam_finder_
```

<a id="sym-716556"></a>

## cv::Stitcher::seamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 244 · function

```
const Ptr<detail::SeamFinder> cv::Stitcher::seamFinder() const
```

AST · строки 244–244

```
244 Возвращает seam_finder_
```

<a id="sym-716557"></a>

## cv::Stitcher::setSeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 245 · function

```
void cv::Stitcher::setSeamFinder(Ptr<detail::SeamFinder> seam_finder)
```

Выполняет присваивание seam_finder_ из seam_finder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в seam_finder_ значение seam_finder
```

<a id="sym-716558"></a>

## cv::Stitcher::blender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 247 · function

```
Ptr<detail::Blender> cv::Stitcher::blender()
```

AST · строки 247–247

```
247 Возвращает blender_
```

<a id="sym-716559"></a>

## cv::Stitcher::blender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 248 · function

```
const Ptr<detail::Blender> cv::Stitcher::blender() const
```

AST · строки 248–248

```
248 Возвращает blender_
```

<a id="sym-716560"></a>

## cv::Stitcher::setBlender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 249 · function

```
void cv::Stitcher::setBlender(Ptr<detail::Blender> b)
```

Выполняет присваивание blender_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в blender_ значение b
```

<a id="sym-716561"></a>

## cv::Stitcher::estimateTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 260 · prototype

```
CV_WRAP Status cv::Stitcher::estimateTransform(InputArrayOfArrays images,InputArrayOfArrays masks=noArray ())
```

Комментарий исходника

```
@brief These functions try to match the given images and to estimate rotations of each camera.

@note Use the functions only if you're aware of the stitching pipeline, otherwise use
Stitcher::stitch.

@param images Input images.
@param masks Masks for each input image specifying where to look for keypoints (optional).
@return Status code.
```

<a id="sym-716562"></a>

## cv::Stitcher::setTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 270 · prototype

```
Status cv::Stitcher::setTransform(InputArrayOfArrays images,const std::vector<detail::CameraParams> & cameras,const std::vector<int> & component)
```

Комментарий исходника

```
@brief These function restors camera rotation and camera intrinsics of each camera
 that can be got with @ref Stitcher::cameras call

@param images Input images.
@param cameras Estimated rotation of cameras for each of the input images.
@param component Indices (0-based) of images constituting the final panorama (optional).
@return Status code.
```

<a id="sym-716563"></a>

## cv::Stitcher::setTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 274 · prototype

```
Status cv::Stitcher::setTransform(InputArrayOfArrays images,const std::vector<detail::CameraParams> & cameras)
```

Комментарий исходника

```
@overload
```

<a id="sym-716564"></a>

## cv::Stitcher::composePanorama

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 277 · prototype

```
CV_WRAP Status cv::Stitcher::composePanorama(OutputArray pano)
```

Комментарий исходника

```
@overload
```

<a id="sym-716565"></a>

## cv::Stitcher::composePanorama

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 289 · prototype

```
CV_WRAP Status cv::Stitcher::composePanorama(InputArrayOfArrays images,OutputArray pano)
```

Комментарий исходника

```
@brief These functions try to compose the given images (or images stored internally from the other function
calls) into the final pano under the assumption that the image transformations were estimated
before.

@note Use the functions only if you're aware of the stitching pipeline, otherwise use
Stitcher::stitch.

@param images Input images.
@param pano Final pano.
@return Status code.
```

<a id="sym-716566"></a>

## cv::Stitcher::stitch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 292 · prototype

```
CV_WRAP Status cv::Stitcher::stitch(InputArrayOfArrays images,OutputArray pano)
```

Комментарий исходника

```
@overload
```

<a id="sym-716567"></a>

## cv::Stitcher::stitch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 300 · prototype

```
CV_WRAP Status cv::Stitcher::stitch(InputArrayOfArrays images,InputArrayOfArrays masks,OutputArray pano)
```

Комментарий исходника

```
@brief These functions try to stitch the given images.

@param images Input images.
@param masks Masks for each input image specifying where to look for keypoints (optional).
@param pano Final pano.
@return Status code.
```

<a id="sym-716568"></a>

## cv::Stitcher::component

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 302 · function

```
std::vector<int> cv::Stitcher::component() const
```

AST · строки 302–302

```
302 Возвращает indices_
```

<a id="sym-716569"></a>

## cv::Stitcher::cameras

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 303 · function

```
std::vector<detail::CameraParams> cv::Stitcher::cameras() const
```

AST · строки 303–303

```
303 Возвращает cameras_
```

<a id="sym-716570"></a>

## cv::Stitcher::workScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 304 · function

```
CV_WRAP double cv::Stitcher::workScale() const
```

AST · строки 304–304

```
304 Возвращает work_scale_
```

<a id="sym-716571"></a>

## cv::Stitcher::resultMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 305 · function

```
UMat cv::Stitcher::resultMask() const
```

AST · строки 305–305

```
305 Возвращает result_mask_
```

<a id="sym-716572"></a>

## cv::Stitcher::matchImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 308 · prototype

```
Status cv::Stitcher::matchImages()
```

Реализация для этой записи пока не установлена.

<a id="sym-716573"></a>

## cv::Stitcher::estimateCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 309 · prototype

```
Status cv::Stitcher::estimateCameraParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-716574"></a>

## cv::createStitcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 346 · prototype

```
CV_DEPRECATED Ptr<Stitcher> cv::createStitcher(bool try_use_gpu=false)
```

Комментарий исходника

```
@deprecated use Stitcher::create
```

<a id="sym-716575"></a>

## cv::createStitcherScans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching.hpp, строка 351 · prototype

```
CV_DEPRECATED Ptr<Stitcher> cv::createStitcherScans(bool try_use_gpu=false)
```

Комментарий исходника

```
@deprecated use Stitcher::create
```

<a id="sym-716576"></a>

## cv::detail::focalsFromHomography

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/autocalib.hpp, строка 67 · prototype

```
void CV_EXPORTS_W cv::detail::focalsFromHomography(const Mat & H,double & f0,double & f1,bool & f0_ok,bool & f1_ok)
```

Комментарий исходника

```
@brief Tries to estimate focal lengths from the given homography under the assumption that the camera
undergoes rotations around its centre only.

@param H Homography.
@param f0 Estimated focal length along X axis.
@param f1 Estimated focal length along Y axis.
@param f0_ok True, if f0 was estimated successfully, false otherwise.
@param f1_ok True, if f1 was estimated successfully, false otherwise.

See "Construction of Panoramic Image Mosaics with Global and Local Alignment"
by Heung-Yeung Shum and Richard Szeliski.
```

<a id="sym-716577"></a>

## cv::detail::estimateFocal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/autocalib.hpp, строка 75 · prototype

```
void CV_EXPORTS cv::detail::estimateFocal(const std::vector<ImageFeatures> & features,const std::vector<MatchesInfo> & pairwise_matches,std::vector<double> & focals)
```

Комментарий исходника

```
@brief Estimates focal lengths for each given camera.

@param features Features of images.
@param pairwise_matches Matches between all image pairs.
@param focals Estimated focal lengths for each camera.
```

<a id="sym-716578"></a>

## cv::detail::calibrateRotatingCamera

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/autocalib.hpp, строка 79 · prototype

```
bool CV_EXPORTS_W cv::detail::calibrateRotatingCamera(const std::vector<Mat> & Hs,CV_OUT Mat & K)
```

Реализация для этой записи пока не установлена.

<a id="sym-716579"></a>

## cv::detail::Blender::~Blender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 66 · function

```
cv::detail::Blender::~Blender()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-716580"></a>

## cv::detail::Blender::createDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 69 · prototype

```
CV_WRAP Ptr<Blender> cv::detail::Blender::createDefault(int type,bool try_gpu=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-716581"></a>

## cv::detail::Blender::prepare

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 76 · prototype

```
CV_WRAP void cv::detail::Blender::prepare(const std::vector<Point> & corners,const std::vector<Size> & sizes)
```

Комментарий исходника

```
@brief Prepares the blender for blending.

@param corners Source images top-left corners
@param sizes Source image sizes
```

<a id="sym-716582"></a>

## cv::detail::Blender::prepare

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 78 · prototype

```
CV_WRAP void cv::detail::Blender::prepare(Rect dst_roi)
```

Комментарий исходника

```
@overload
```

<a id="sym-716583"></a>

## cv::detail::Blender::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 85 · prototype

```
CV_WRAP void cv::detail::Blender::feed(InputArray img,InputArray mask,Point tl)
```

Комментарий исходника

```
@brief Processes the image.

@param img Source image
@param mask Source image mask
@param tl Source image top-left corners
```

<a id="sym-716584"></a>

## cv::detail::Blender::blend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 91 · prototype

```
CV_WRAP void cv::detail::Blender::blend(CV_IN_OUT InputOutputArray dst,CV_IN_OUT InputOutputArray dst_mask)
```

Комментарий исходника

```
@brief Blends and returns the final pano.

@param dst Final pano
@param dst_mask Final pano mask
```

<a id="sym-716585"></a>

## cv::detail::FeatherBlender::FeatherBlender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 103 · prototype

```
CV_WRAP cv::detail::FeatherBlender::FeatherBlender(float sharpness=0.02f)
```

Реализация для этой записи пока не установлена.

<a id="sym-716586"></a>

## cv::detail::FeatherBlender::sharpness

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 105 · function

```
CV_WRAP float cv::detail::FeatherBlender::sharpness() const
```

AST · строки 105–105

```
105 Возвращает sharpness_
```

<a id="sym-716587"></a>

## cv::detail::FeatherBlender::setSharpness

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 106 · function

```
CV_WRAP void cv::detail::FeatherBlender::setSharpness(float val)
```

Выполняет присваивание sharpness_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в sharpness_ значение val
```

<a id="sym-716588"></a>

## cv::detail::FeatherBlender::prepare

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 108 · prototype

```
CV_WRAP void cv::detail::FeatherBlender::prepare(Rect dst_roi)
```

Реализация для этой записи пока не установлена.

<a id="sym-716589"></a>

## cv::detail::FeatherBlender::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 109 · prototype

```
CV_WRAP void cv::detail::FeatherBlender::feed(InputArray img,InputArray mask,Point tl)
```

Реализация для этой записи пока не установлена.

<a id="sym-716590"></a>

## cv::detail::FeatherBlender::blend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 110 · prototype

```
CV_WRAP void cv::detail::FeatherBlender::blend(InputOutputArray dst,InputOutputArray dst_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716591"></a>

## cv::detail::FeatherBlender::createWeightMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 114 · prototype

```
CV_WRAP Rect cv::detail::FeatherBlender::createWeightMaps(const std::vector<UMat> & masks,const std::vector<Point> & corners,CV_IN_OUT std::vector<UMat> & weight_maps)
```

Комментарий исходника

```
! Creates weight maps for fixed set of source images by their masks and top-left corners.
! Final image can be obtained by simple weighting of the source images.
```

<a id="sym-716592"></a>

## cv::detail::FeatherBlender::FeatherBlender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 123 · function

```
cv::detail::FeatherBlender::FeatherBlender(float _sharpness)
```

Передаёт управление setSharpness с аргументами _sharpness. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает setSharpness(_sharpness)
```

<a id="sym-716593"></a>

## cv::detail::MultiBandBlender::MultiBandBlender

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 130 · prototype

```
CV_WRAP cv::detail::MultiBandBlender::MultiBandBlender(int try_gpu=false,int num_bands=5,int weight_type=CV_32F)
```

Реализация для этой записи пока не установлена.

<a id="sym-716594"></a>

## cv::detail::MultiBandBlender::numBands

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 132 · function

```
CV_WRAP int cv::detail::MultiBandBlender::numBands() const
```

AST · строки 132–132

```
132 Возвращает actual_num_bands_
```

<a id="sym-716595"></a>

## cv::detail::MultiBandBlender::setNumBands

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 133 · function

```
CV_WRAP void cv::detail::MultiBandBlender::setNumBands(int val)
```

Выполняет присваивание actual_num_bands_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в actual_num_bands_ значение val
```

<a id="sym-716596"></a>

## cv::detail::MultiBandBlender::prepare

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 135 · prototype

```
CV_WRAP void cv::detail::MultiBandBlender::prepare(Rect dst_roi)
```

Реализация для этой записи пока не установлена.

<a id="sym-716597"></a>

## cv::detail::MultiBandBlender::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 136 · prototype

```
CV_WRAP void cv::detail::MultiBandBlender::feed(InputArray img,InputArray mask,Point tl)
```

Реализация для этой записи пока не установлена.

<a id="sym-716598"></a>

## cv::detail::MultiBandBlender::blend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 137 · prototype

```
CV_WRAP void cv::detail::MultiBandBlender::blend(CV_IN_OUT InputOutputArray dst,CV_IN_OUT InputOutputArray dst_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716599"></a>

## cv::detail::normalizeUsingWeightMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 168 · prototype

```
void CV_EXPORTS_W cv::detail::normalizeUsingWeightMap(InputArray weight,CV_IN_OUT InputOutputArray src)
```

Реализация для этой записи пока не установлена.

<a id="sym-716600"></a>

## cv::detail::createWeightMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 170 · prototype

```
void CV_EXPORTS_W cv::detail::createWeightMap(InputArray mask,float sharpness,CV_IN_OUT InputOutputArray weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-716601"></a>

## cv::detail::createLaplacePyr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 172 · prototype

```
void CV_EXPORTS_W cv::detail::createLaplacePyr(InputArray img,int num_levels,CV_IN_OUT std::vector<UMat> & pyr)
```

Реализация для этой записи пока не установлена.

<a id="sym-716602"></a>

## cv::detail::createLaplacePyrGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 173 · prototype

```
void CV_EXPORTS_W cv::detail::createLaplacePyrGpu(InputArray img,int num_levels,CV_IN_OUT std::vector<UMat> & pyr)
```

Реализация для этой записи пока не установлена.

<a id="sym-716603"></a>

## cv::detail::restoreImageFromLaplacePyr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 176 · prototype

```
void CV_EXPORTS_W cv::detail::restoreImageFromLaplacePyr(CV_IN_OUT std::vector<UMat> & pyr)
```

Комментарий исходника

```
Restores source image
```

<a id="sym-716604"></a>

## cv::detail::restoreImageFromLaplacePyrGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/blenders.hpp, строка 177 · prototype

```
void CV_EXPORTS_W cv::detail::restoreImageFromLaplacePyrGpu(CV_IN_OUT std::vector<UMat> & pyr)
```

Реализация для этой записи пока не установлена.

<a id="sym-716605"></a>

## cv::detail::CameraParams::CameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/camera.hpp, строка 60 · prototype

```
cv::detail::CameraParams::CameraParams()
```

Вхождение вызова · строки 60–60

```
60 В теле другой функции вызывается CameraParams(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716606"></a>

## cv::detail::CameraParams::CameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/camera.hpp, строка 61 · prototype

```
cv::detail::CameraParams::CameraParams(const CameraParams & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-716607"></a>

## cv::detail::CameraParams::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/camera.hpp, строка 62 · prototype

```
CameraParams & cv::detail::CameraParams::operator =(const CameraParams & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-716608"></a>

## cv::detail::CameraParams::K

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/camera.hpp, строка 63 · prototype

```
CV_WRAP Mat cv::detail::CameraParams::K() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716609"></a>

## cv::detail::ExposureCompensator::ExposureCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 63 · function

```
cv::detail::ExposureCompensator::ExposureCompensator()
```

AST · строки 63–63

```
63 Инициализирует — : updateGain(true)
63 Пустое тело функции.
```

<a id="sym-716610"></a>

## cv::detail::ExposureCompensator::~ExposureCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 64 · function

```
cv::detail::ExposureCompensator::~ExposureCompensator()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-716611"></a>

## cv::detail::ExposureCompensator::createDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 67 · prototype

```
CV_WRAP Ptr<ExposureCompensator> cv::detail::ExposureCompensator::createDefault(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-716612"></a>

## cv::detail::ExposureCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 75 · prototype

```
CV_WRAP void cv::detail::ExposureCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<UMat> & masks)
```

Комментарий исходника

```
@param corners Source image top-left corners
@param images Source images
@param masks Image masks to update (second value in pair specifies the value which should be used
to detect where image is)
```

<a id="sym-716613"></a>

## cv::detail::ExposureCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 78 · prototype

```
void cv::detail::ExposureCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716614"></a>

## cv::detail::ExposureCompensator::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 87 · prototype

```
CV_WRAP void cv::detail::ExposureCompensator::apply(int index,Point corner,InputOutputArray image,InputArray mask)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716615"></a>

## cv::detail::ExposureCompensator::getMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 88 · function

```
CV_WRAP void cv::detail::ExposureCompensator::getMatGains(CV_OUT std::vector<Mat> &)
```

Передаёт управление CV_Error с аргументами Error::StsInternal, "". Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает CV_Error(Error::StsInternal, "")
```

<a id="sym-716616"></a>

## cv::detail::ExposureCompensator::setMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 89 · function

```
CV_WRAP void cv::detail::ExposureCompensator::setMatGains(std::vector<Mat> &)
```

Передаёт управление CV_Error с аргументами Error::StsInternal, "". Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает CV_Error(Error::StsInternal, "")
```

<a id="sym-716617"></a>

## cv::detail::ExposureCompensator::setUpdateGain

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 90 · function

```
CV_WRAP void cv::detail::ExposureCompensator::setUpdateGain(bool b)
```

Выполняет присваивание updateGain из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в updateGain значение b
```

<a id="sym-716618"></a>

## cv::detail::ExposureCompensator::getUpdateGain

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 91 · function

```
CV_WRAP bool cv::detail::ExposureCompensator::getUpdateGain()
```

AST · строки 91–91

```
91 Возвращает updateGain
```

<a id="sym-716619"></a>

## cv::detail::NoExposureCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 101 · function

```
void cv::detail::NoExposureCompensator::feed(const std::vector<Point> &,const std::vector<UMat> &,const std::vector<std::pair<UMat,uchar>> &)
```

AST · строки 101–102

```
102 Пустое тело функции.
```

<a id="sym-716620"></a>

## cv::detail::NoExposureCompensator::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 103 · function

```
CV_WRAP void cv::detail::NoExposureCompensator::apply(int,Point,InputOutputArray,InputArray)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-716621"></a>

## cv::detail::NoExposureCompensator::getMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 104 · function

```
CV_WRAP void cv::detail::NoExposureCompensator::getMatGains(CV_OUT std::vector<Mat> & umv)
```

Границы Ctags · строки 104–104

```
104 Вызывает umv.clear()
104 Завершает вызов без значения
```

<a id="sym-716622"></a>

## cv::detail::NoExposureCompensator::setMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 105 · function

```
CV_WRAP void cv::detail::NoExposureCompensator::setMatGains(std::vector<Mat> & umv)
```

Границы Ctags · строки 105–105

```
105 Вызывает umv.clear()
105 Завершает вызов без значения
```

<a id="sym-716623"></a>

## cv::detail::GainCompensator::GainCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 115 · function

```
CV_WRAP cv::detail::GainCompensator::GainCompensator()
```

Границы Ctags · строки 115–116

```
116 Пустое тело функции.
```

<a id="sym-716624"></a>

## cv::detail::GainCompensator::GainCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 117 · function

```
CV_WRAP cv::detail::GainCompensator::GainCompensator(int nr_feeds)
```

Границы Ctags · строки 117–118

```
118 Пустое тело функции.
```

<a id="sym-716625"></a>

## cv::detail::GainCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 119 · prototype

```
void cv::detail::GainCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716626"></a>

## cv::detail::GainCompensator::singleFeed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 121 · prototype

```
void cv::detail::GainCompensator::singleFeed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716627"></a>

## cv::detail::GainCompensator::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 123 · prototype

```
CV_WRAP void cv::detail::GainCompensator::apply(int index,Point corner,InputOutputArray image,InputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716628"></a>

## cv::detail::GainCompensator::getMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 124 · prototype

```
CV_WRAP void cv::detail::GainCompensator::getMatGains(CV_OUT std::vector<Mat> & umv)
```

Реализация для этой записи пока не установлена.

<a id="sym-716629"></a>

## cv::detail::GainCompensator::setMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 125 · prototype

```
CV_WRAP void cv::detail::GainCompensator::setMatGains(std::vector<Mat> & umv)
```

Реализация для этой записи пока не установлена.

<a id="sym-716630"></a>

## cv::detail::GainCompensator::setNrFeeds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 126 · function

```
CV_WRAP void cv::detail::GainCompensator::setNrFeeds(int nr_feeds)
```

Выполняет присваивание nr_feeds_ из nr_feeds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в nr_feeds_ значение nr_feeds
```

<a id="sym-716631"></a>

## cv::detail::GainCompensator::getNrFeeds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 127 · function

```
CV_WRAP int cv::detail::GainCompensator::getNrFeeds()
```

AST · строки 127–127

```
127 Возвращает nr_feeds_
```

<a id="sym-716632"></a>

## cv::detail::GainCompensator::setSimilarityThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 128 · function

```
CV_WRAP void cv::detail::GainCompensator::setSimilarityThreshold(double similarity_threshold)
```

Выполняет присваивание similarity_threshold_ из similarity_threshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в similarity_threshold_ значение similarity_threshold
```

<a id="sym-716633"></a>

## cv::detail::GainCompensator::getSimilarityThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 129 · function

```
CV_WRAP double cv::detail::GainCompensator::getSimilarityThreshold() const
```

AST · строки 129–129

```
129 Возвращает similarity_threshold_
```

<a id="sym-716634"></a>

## cv::detail::GainCompensator::prepareSimilarityMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 130 · prototype

```
void cv::detail::GainCompensator::prepareSimilarityMask(const std::vector<Point> & corners,const std::vector<UMat> & images)
```

Реализация для этой записи пока не установлена.

<a id="sym-716635"></a>

## cv::detail::GainCompensator::gains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 131 · prototype

```
std::vector<double> cv::detail::GainCompensator::gains() const
```

Реализация для этой записи пока не установлена.

<a id="sym-716636"></a>

## cv::detail::GainCompensator::buildSimilarityMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 134 · prototype

```
UMat cv::detail::GainCompensator::buildSimilarityMask(InputArray src_array1,InputArray src_array2)
```

Реализация для этой записи пока не установлена.

<a id="sym-716637"></a>

## cv::detail::ChannelsCompensator::ChannelsCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 148 · function

```
CV_WRAP cv::detail::ChannelsCompensator::ChannelsCompensator(int nr_feeds=1)
```

Границы Ctags · строки 148–149

```
149 Пустое тело функции.
```

<a id="sym-716638"></a>

## cv::detail::ChannelsCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 150 · prototype

```
void cv::detail::ChannelsCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716639"></a>

## cv::detail::ChannelsCompensator::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 152 · prototype

```
CV_WRAP void cv::detail::ChannelsCompensator::apply(int index,Point corner,InputOutputArray image,InputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716640"></a>

## cv::detail::ChannelsCompensator::getMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 153 · prototype

```
CV_WRAP void cv::detail::ChannelsCompensator::getMatGains(CV_OUT std::vector<Mat> & umv)
```

Реализация для этой записи пока не установлена.

<a id="sym-716641"></a>

## cv::detail::ChannelsCompensator::setMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 154 · prototype

```
CV_WRAP void cv::detail::ChannelsCompensator::setMatGains(std::vector<Mat> & umv)
```

Реализация для этой записи пока не установлена.

<a id="sym-716642"></a>

## cv::detail::ChannelsCompensator::setNrFeeds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 155 · function

```
CV_WRAP void cv::detail::ChannelsCompensator::setNrFeeds(int nr_feeds)
```

Выполняет присваивание nr_feeds_ из nr_feeds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–155

```
155 Записывает в nr_feeds_ значение nr_feeds
```

<a id="sym-716643"></a>

## cv::detail::ChannelsCompensator::getNrFeeds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 156 · function

```
CV_WRAP int cv::detail::ChannelsCompensator::getNrFeeds()
```

AST · строки 156–156

```
156 Возвращает nr_feeds_
```

<a id="sym-716644"></a>

## cv::detail::ChannelsCompensator::setSimilarityThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 157 · function

```
CV_WRAP void cv::detail::ChannelsCompensator::setSimilarityThreshold(double similarity_threshold)
```

Выполняет присваивание similarity_threshold_ из similarity_threshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в similarity_threshold_ значение similarity_threshold
```

<a id="sym-716645"></a>

## cv::detail::ChannelsCompensator::getSimilarityThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 158 · function

```
CV_WRAP double cv::detail::ChannelsCompensator::getSimilarityThreshold() const
```

AST · строки 158–158

```
158 Возвращает similarity_threshold_
```

<a id="sym-716646"></a>

## cv::detail::ChannelsCompensator::gains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 159 · function

```
std::vector<Scalar> cv::detail::ChannelsCompensator::gains() const
```

AST · строки 159–159

```
159 Возвращает gains_
```

<a id="sym-716647"></a>

## cv::detail::BlocksCompensator::BlocksCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 172 · function

```
cv::detail::BlocksCompensator::BlocksCompensator(int bl_width=32,int bl_height=32,int nr_feeds=1)
```

AST · строки 172–174

```
173 Инициализирует — : bl_width_(bl_width), bl_height_(bl_height), nr_feeds_(nr_feeds), nr_gain_filtering_iterations_(2), similarity_threshold_(1)
174 Пустое тело функции.
```

<a id="sym-716648"></a>

## cv::detail::BlocksCompensator::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 175 · prototype

```
CV_WRAP void cv::detail::BlocksCompensator::apply(int index,Point corner,InputOutputArray image,InputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716649"></a>

## cv::detail::BlocksCompensator::getMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 176 · prototype

```
CV_WRAP void cv::detail::BlocksCompensator::getMatGains(CV_OUT std::vector<Mat> & umv)
```

Реализация для этой записи пока не установлена.

<a id="sym-716650"></a>

## cv::detail::BlocksCompensator::setMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 177 · prototype

```
CV_WRAP void cv::detail::BlocksCompensator::setMatGains(std::vector<Mat> & umv)
```

Реализация для этой записи пока не установлена.

<a id="sym-716651"></a>

## cv::detail::BlocksCompensator::setNrFeeds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 178 · function

```
CV_WRAP void cv::detail::BlocksCompensator::setNrFeeds(int nr_feeds)
```

Выполняет присваивание nr_feeds_ из nr_feeds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–178

```
178 Записывает в nr_feeds_ значение nr_feeds
```

<a id="sym-716652"></a>

## cv::detail::BlocksCompensator::getNrFeeds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 179 · function

```
CV_WRAP int cv::detail::BlocksCompensator::getNrFeeds()
```

AST · строки 179–179

```
179 Возвращает nr_feeds_
```

<a id="sym-716653"></a>

## cv::detail::BlocksCompensator::setSimilarityThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 180 · function

```
CV_WRAP void cv::detail::BlocksCompensator::setSimilarityThreshold(double similarity_threshold)
```

Выполняет присваивание similarity_threshold_ из similarity_threshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в similarity_threshold_ значение similarity_threshold
```

<a id="sym-716654"></a>

## cv::detail::BlocksCompensator::getSimilarityThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 181 · function

```
CV_WRAP double cv::detail::BlocksCompensator::getSimilarityThreshold() const
```

AST · строки 181–181

```
181 Возвращает similarity_threshold_
```

<a id="sym-716655"></a>

## cv::detail::BlocksCompensator::setBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 182 · function

```
CV_WRAP void cv::detail::BlocksCompensator::setBlockSize(int width,int height)
```

AST · строки 182–182

```
182 Записывает в bl_width_ значение width
182 Записывает в bl_height_ значение height
```

<a id="sym-716656"></a>

## cv::detail::BlocksCompensator::setBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 183 · function

```
CV_WRAP void cv::detail::BlocksCompensator::setBlockSize(Size size)
```

Передаёт управление setBlockSize с аргументами size.width, size.height. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает setBlockSize(size.width, size.height)
```

<a id="sym-716657"></a>

## cv::detail::BlocksCompensator::getBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 184 · function

```
CV_WRAP Size cv::detail::BlocksCompensator::getBlockSize() const
```

Возвращает результат Size с аргументами bl_width_, bl_height_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает Size(bl_width_, bl_height_)
```

<a id="sym-716658"></a>

## cv::detail::BlocksCompensator::setNrGainsFilteringIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 185 · function

```
CV_WRAP void cv::detail::BlocksCompensator::setNrGainsFilteringIterations(int nr_iterations)
```

Выполняет присваивание nr_gain_filtering_iterations_ из nr_iterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в nr_gain_filtering_iterations_ значение nr_iterations
```

<a id="sym-716659"></a>

## cv::detail::BlocksCompensator::getNrGainsFilteringIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 186 · function

```
CV_WRAP int cv::detail::BlocksCompensator::getNrGainsFilteringIterations() const
```

AST · строки 186–186

```
186 Возвращает nr_gain_filtering_iterations_
```

<a id="sym-716660"></a>

## cv::detail::BlocksCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 190 · prototype

```
void cv::detail::BlocksCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716661"></a>

## cv::detail::BlocksCompensator::getGainMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 194 · prototype

```
UMat cv::detail::BlocksCompensator::getGainMap(const GainCompensator & compensator,int bl_idx,Size bl_per_img)
```

Реализация для этой записи пока не установлена.

<a id="sym-716662"></a>

## cv::detail::BlocksCompensator::getGainMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 195 · prototype

```
UMat cv::detail::BlocksCompensator::getGainMap(const ChannelsCompensator & compensator,int bl_idx,Size bl_per_img)
```

Реализация для этой записи пока не установлена.

<a id="sym-716663"></a>

## cv::detail::BlocksGainCompensator::BlocksGainCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 211 · function

```
CV_WRAP cv::detail::BlocksGainCompensator::BlocksGainCompensator(int bl_width=32,int bl_height=32)
```

Границы Ctags · строки 211–212

```
212 Пустое тело функции.
```

<a id="sym-716664"></a>

## cv::detail::BlocksGainCompensator::BlocksGainCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 213 · function

```
CV_WRAP cv::detail::BlocksGainCompensator::BlocksGainCompensator(int bl_width,int bl_height,int nr_feeds)
```

Границы Ctags · строки 213–214

```
214 Пустое тело функции.
```

<a id="sym-716665"></a>

## cv::detail::BlocksGainCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 216 · prototype

```
void cv::detail::BlocksGainCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716666"></a>

## cv::detail::BlocksGainCompensator::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 220 · function

```
CV_WRAP void cv::detail::BlocksGainCompensator::apply(int index,Point corner,InputOutputArray image,InputArray mask)
```

Передаёт управление BlocksCompensator::apply с аргументами index, corner, image, mask. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 220–221

```
221 Вызывает BlocksCompensator::apply(index, corner, image, mask)
```

<a id="sym-716667"></a>

## cv::detail::BlocksGainCompensator::getMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 223 · function

```
CV_WRAP void cv::detail::BlocksGainCompensator::getMatGains(CV_OUT std::vector<Mat> & umv)
```

Передаёт управление BlocksCompensator::getMatGains с аргументами umv. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 223–223

```
223 Вызывает BlocksCompensator::getMatGains(umv)
```

<a id="sym-716668"></a>

## cv::detail::BlocksGainCompensator::setMatGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 225 · function

```
CV_WRAP void cv::detail::BlocksGainCompensator::setMatGains(std::vector<Mat> & umv)
```

Передаёт управление BlocksCompensator::setMatGains с аргументами umv. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 225–225

```
225 Вызывает BlocksCompensator::setMatGains(umv)
```

<a id="sym-716669"></a>

## cv::detail::BlocksChannelsCompensator::BlocksChannelsCompensator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 234 · function

```
CV_WRAP cv::detail::BlocksChannelsCompensator::BlocksChannelsCompensator(int bl_width=32,int bl_height=32,int nr_feeds=1)
```

Границы Ctags · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-716670"></a>

## cv::detail::BlocksChannelsCompensator::feed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/exposure_compensate.hpp, строка 237 · prototype

```
void cv::detail::BlocksChannelsCompensator::feed(const std::vector<Point> & corners,const std::vector<UMat> & images,const std::vector<std::pair<UMat,uchar>> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716671"></a>

## cv::detail::ImageFeatures::getKeypoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 64 · function

```
CV_WRAP std::vector<KeyPoint> cv::detail::ImageFeatures::getKeypoints()
```

Границы Ctags · строки 64–64

```
64 Возвращает keypoints
```

<a id="sym-716672"></a>

## cv::detail::computeImageFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 73 · prototype

```
CV_EXPORTS_W void cv::detail::computeImageFeatures(const Ptr<Feature2D> & featuresFinder,InputArrayOfArrays images,CV_OUT std::vector<ImageFeatures> & features,InputArrayOfArrays masks=noArray ())
```

Комментарий исходника

```
@brief

@param featuresFinder
@param images
@param features
@param masks
```

<a id="sym-716673"></a>

## cv::detail::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 86 · prototype

```
cv::detail::CV_EXPORTS_AS(computeImageFeatures2)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief

@param featuresFinder
@param image
@param features
@param mask
```

<a id="sym-716674"></a>

## cv::detail::MatchesInfo::MatchesInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 101 · prototype

```
cv::detail::MatchesInfo::MatchesInfo()
```

Вхождение вызова · строки 101–101

```
101 В теле другой функции вызывается MatchesInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716675"></a>

## cv::detail::MatchesInfo::MatchesInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 102 · prototype

```
cv::detail::MatchesInfo::MatchesInfo(const MatchesInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-716676"></a>

## cv::detail::MatchesInfo::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 103 · prototype

```
MatchesInfo & cv::detail::MatchesInfo::operator =(const MatchesInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-716677"></a>

## cv::detail::MatchesInfo::getMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 112 · function

```
CV_WRAP std::vector<DMatch> cv::detail::MatchesInfo::getMatches()
```

Границы Ctags · строки 112–112

```
112 Возвращает matches
```

<a id="sym-716678"></a>

## cv::detail::MatchesInfo::getInliers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 113 · function

```
CV_WRAP std::vector<uchar> cv::detail::MatchesInfo::getInliers()
```

Границы Ctags · строки 113–113

```
113 Возвращает inliers_mask
```

<a id="sym-716679"></a>

## cv::detail::FeaturesMatcher::~FeaturesMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 120 · function

```
CV_WRAP cv::detail::FeaturesMatcher::~FeaturesMatcher()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-716680"></a>

## cv::detail::FeaturesMatcher::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 127 · function

```
cv::detail::FeaturesMatcher::CV_WRAP_AS(apply)
```

Передаёт управление match с аргументами features1, features2, matches_info. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 127–128

```
128 Вызывает match(features1, features2, matches_info)
```

<a id="sym-716681"></a>

## cv::detail::FeaturesMatcher::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 140 · prototype

```
cv::detail::FeaturesMatcher::CV_WRAP_AS(apply2)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@brief Performs images matching.

@param features Features of the source images
@param pairwise_matches Found pairwise matches
@param mask Mask indicating which image pairs must be matched

The function is parallelized with the TBB library.

@sa detail::MatchesInfo
```

<a id="sym-716682"></a>

## cv::detail::FeaturesMatcher::isThreadSafe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 145 · function

```
CV_WRAP bool cv::detail::FeaturesMatcher::isThreadSafe() const
```

AST · строки 145–145

```
145 Возвращает is_thread_safe_
```

<a id="sym-716683"></a>

## cv::detail::FeaturesMatcher::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 149 · function

```
CV_WRAP void cv::detail::FeaturesMatcher::collectGarbage()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-716684"></a>

## cv::detail::FeaturesMatcher::FeaturesMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 152 · function

```
cv::detail::FeaturesMatcher::FeaturesMatcher(bool is_thread_safe=false)
```

AST · строки 152–152

```
152 Инициализирует — : is_thread_safe_(is_thread_safe)
152 Пустое тело функции.
```

<a id="sym-716685"></a>

## cv::detail::FeaturesMatcher::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 161 · prototype

```
void cv::detail::FeaturesMatcher::match(const ImageFeatures & features1,const ImageFeatures & features2,MatchesInfo & matches_info)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716686"></a>

## cv::detail::BestOf2NearestMatcher::BestOf2NearestMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 184 · prototype

```
CV_WRAP cv::detail::BestOf2NearestMatcher::BestOf2NearestMatcher(bool try_use_gpu=false,float match_conf=0.3f,int num_matches_thresh1=6,int num_matches_thresh2=6)
```

Комментарий исходника

```
@brief Constructs a "best of 2 nearest" matcher.

@param try_use_gpu Should try to use GPU or not
@param match_conf Match distances ration threshold
@param num_matches_thresh1 Minimum number of matches required for the 2D projective transform
estimation used in the inliers classification step
@param num_matches_thresh2 Minimum number of matches required for the 2D projective transform
re-estimation on inliers
```

<a id="sym-716687"></a>

## cv::detail::BestOf2NearestMatcher::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 187 · prototype

```
CV_WRAP void cv::detail::BestOf2NearestMatcher::collectGarbage()
```

Реализация для этой записи пока не установлена.

<a id="sym-716688"></a>

## cv::detail::BestOf2NearestMatcher::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 188 · prototype

```
CV_WRAP Ptr<BestOf2NearestMatcher> cv::detail::BestOf2NearestMatcher::create(bool try_use_gpu=false,float match_conf=0.3f,int num_matches_thresh1=6,int num_matches_thresh2=6)
```

Реализация для этой записи пока не установлена.

<a id="sym-716689"></a>

## cv::detail::BestOf2NearestMatcher::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 193 · prototype

```
void cv::detail::BestOf2NearestMatcher::match(const ImageFeatures & features1,const ImageFeatures & features2,MatchesInfo & matches_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-716690"></a>

## cv::detail::BestOf2NearestRangeMatcher::BestOf2NearestRangeMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 202 · prototype

```
CV_WRAP cv::detail::BestOf2NearestRangeMatcher::BestOf2NearestRangeMatcher(int range_width=5,bool try_use_gpu=false,float match_conf=0.3f,int num_matches_thresh1=6,int num_matches_thresh2=6)
```

Реализация для этой записи пока не установлена.

<a id="sym-716691"></a>

## cv::detail::BestOf2NearestRangeMatcher::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 205 · prototype

```
void cv::detail::BestOf2NearestRangeMatcher::operator ()(const std::vector<ImageFeatures> & features,std::vector<MatchesInfo> & pairwise_matches,const cv::UMat & mask=cv::UMat ())
```

Реализация для этой записи пока не установлена.

<a id="sym-716692"></a>

## cv::detail::AffineBestOf2NearestMatcher::AffineBestOf2NearestMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 237 · function

```
CV_WRAP cv::detail::AffineBestOf2NearestMatcher::AffineBestOf2NearestMatcher(bool full_affine=false,bool try_use_gpu=false,float match_conf=0.3f,int num_matches_thresh1=6)
```

Границы Ctags · строки 237–240

```
240 Пустое тело функции.
```

<a id="sym-716693"></a>

## cv::detail::AffineBestOf2NearestMatcher::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/matchers.hpp, строка 243 · prototype

```
void cv::detail::AffineBestOf2NearestMatcher::match(const ImageFeatures & features1,const ImageFeatures & features2,MatchesInfo & matches_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-716694"></a>

## cv::detail::Estimator::~Estimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 68 · function

```
cv::detail::Estimator::~Estimator()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-716695"></a>

## cv::detail::Estimator::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 77 · function

```
cv::detail::Estimator::CV_WRAP_AS(apply)
```

Возвращает результат estimate с аргументами features, pairwise_matches, cameras. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–82

```
81 Возвращает estimate(features, pairwise_matches, cameras)
```

<a id="sym-716696"></a>

## cv::detail::Estimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 93 · prototype

```
bool cv::detail::Estimator::estimate(const std::vector<ImageFeatures> & features,const std::vector<MatchesInfo> & pairwise_matches,CV_OUT std::vector<CameraParams> & cameras)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716697"></a>

## cv::detail::HomographyBasedEstimator::HomographyBasedEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 103 · function

```
CV_WRAP cv::detail::HomographyBasedEstimator::HomographyBasedEstimator(bool is_focals_estimated=false)
```

Границы Ctags · строки 103–104

```
104 Пустое тело функции.
```

<a id="sym-716698"></a>

## cv::detail::HomographyBasedEstimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 107 · prototype

```
bool cv::detail::HomographyBasedEstimator::estimate(const std::vector<ImageFeatures> & features,const std::vector<MatchesInfo> & pairwise_matches,std::vector<CameraParams> & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-716699"></a>

## cv::detail::AffineBasedEstimator::AffineBasedEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 124 · function

```
CV_WRAP cv::detail::AffineBasedEstimator::AffineBasedEstimator()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-716700"></a>

## cv::detail::AffineBasedEstimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 126 · prototype

```
bool cv::detail::AffineBasedEstimator::estimate(const std::vector<ImageFeatures> & features,const std::vector<MatchesInfo> & pairwise_matches,std::vector<CameraParams> & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-716701"></a>

## cv::detail::BundleAdjusterBase::refinementMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 136 · function

```
CV_WRAP const Mat cv::detail::BundleAdjusterBase::refinementMask() const
```

Возвращает результат refinement_mask_.clone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает refinement_mask_.clone()
```

<a id="sym-716702"></a>

## cv::detail::BundleAdjusterBase::setRefinementMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 137 · function

```
CV_WRAP void cv::detail::BundleAdjusterBase::setRefinementMask(const Mat & mask)
```

AST · строки 137–141

```
139 Вызывает CV_Assert(mask.type() == CV_8U && mask.size() == Size(3, 3))
140 Записывает в refinement_mask_ значение mask.clone()
```

<a id="sym-716703"></a>

## cv::detail::BundleAdjusterBase::confThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 143 · function

```
CV_WRAP double cv::detail::BundleAdjusterBase::confThresh() const
```

AST · строки 143–143

```
143 Возвращает conf_thresh_
```

<a id="sym-716704"></a>

## cv::detail::BundleAdjusterBase::setConfThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 144 · function

```
CV_WRAP void cv::detail::BundleAdjusterBase::setConfThresh(double conf_thresh)
```

Выполняет присваивание conf_thresh_ из conf_thresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в conf_thresh_ значение conf_thresh
```

<a id="sym-716705"></a>

## cv::detail::BundleAdjusterBase::termCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 146 · function

```
CV_WRAP TermCriteria cv::detail::BundleAdjusterBase::termCriteria()
```

AST · строки 146–146

```
146 Возвращает term_criteria_
```

<a id="sym-716706"></a>

## cv::detail::BundleAdjusterBase::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 147 · function

```
CV_WRAP void cv::detail::BundleAdjusterBase::setTermCriteria(const TermCriteria & term_criteria)
```

Выполняет присваивание term_criteria_ из term_criteria. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в term_criteria_ значение term_criteria
```

<a id="sym-716707"></a>

## cv::detail::BundleAdjusterBase::BundleAdjusterBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 155 · function

```
cv::detail::BundleAdjusterBase::BundleAdjusterBase(int num_params_per_cam,int num_errs_per_measurement)
```

AST · строки 155–164

```
156 Инициализирует — : num_images_(0), total_num_matches_(0), num_params_per_cam_(num_params_per_cam), num_errs_per_measurement_(num_errs_per_measurement), features_(0), pairwise_matches_(0), conf_thresh_(0)
161 Вызывает setRefinementMask(Mat::ones(3, 3, CV_8U))
162 Вызывает setConfThresh(1.)
163 Вызывает setTermCriteria(TermCriteria(TermCriteria::EPS + TermCriteria::COUNT, 1000, DBL_EPSILON))
```

<a id="sym-716708"></a>

## cv::detail::BundleAdjusterBase::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 167 · prototype

```
bool cv::detail::BundleAdjusterBase::estimate(const std::vector<ImageFeatures> & features,const std::vector<MatchesInfo> & pairwise_matches,std::vector<CameraParams> & cameras)
```

Комментарий исходника

```
Runs bundle adjustment
```

<a id="sym-716709"></a>

## cv::detail::BundleAdjusterBase::setUpInitialCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 175 · prototype

```
void cv::detail::BundleAdjusterBase::setUpInitialCameraParams(const std::vector<CameraParams> & cameras)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716710"></a>

## cv::detail::BundleAdjusterBase::obtainRefinedCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 180 · prototype

```
void cv::detail::BundleAdjusterBase::obtainRefinedCameraParams(std::vector<CameraParams> & cameras) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716711"></a>

## cv::detail::BundleAdjusterBase::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 185 · prototype

```
void cv::detail::BundleAdjusterBase::calcError(Mat & err)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716712"></a>

## cv::detail::BundleAdjusterBase::calcJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 191 · prototype

```
void cv::detail::BundleAdjusterBase::calcJacobian(Mat & jac)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716713"></a>

## cv::detail::NoBundleAdjuster::NoBundleAdjuster

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 224 · function

```
CV_WRAP cv::detail::NoBundleAdjuster::NoBundleAdjuster()
```

Границы Ctags · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-716714"></a>

## cv::detail::NoBundleAdjuster::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 227 · function

```
bool cv::detail::NoBundleAdjuster::estimate(const std::vector<ImageFeatures> &,const std::vector<MatchesInfo> &,std::vector<CameraParams> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 227–231

```
230 Возвращает true
```

<a id="sym-716715"></a>

## cv::detail::NoBundleAdjuster::setUpInitialCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 232 · function

```
void cv::detail::NoBundleAdjuster::setUpInitialCameraParams(const std::vector<CameraParams> &)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-716716"></a>

## cv::detail::NoBundleAdjuster::obtainRefinedCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 233 · function

```
void cv::detail::NoBundleAdjuster::obtainRefinedCameraParams(std::vector<CameraParams> &) const
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-716717"></a>

## cv::detail::NoBundleAdjuster::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 234 · function

```
void cv::detail::NoBundleAdjuster::calcError(Mat &)
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-716718"></a>

## cv::detail::NoBundleAdjuster::calcJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 235 · function

```
void cv::detail::NoBundleAdjuster::calcJacobian(Mat &)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-716719"></a>

## cv::detail::BundleAdjusterReproj::BundleAdjusterReproj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 248 · function

```
CV_WRAP cv::detail::BundleAdjusterReproj::BundleAdjusterReproj()
```

Границы Ctags · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-716720"></a>

## cv::detail::BundleAdjusterReproj::setUpInitialCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 251 · prototype

```
void cv::detail::BundleAdjusterReproj::setUpInitialCameraParams(const std::vector<CameraParams> & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-716721"></a>

## cv::detail::BundleAdjusterReproj::obtainRefinedCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 252 · prototype

```
void cv::detail::BundleAdjusterReproj::obtainRefinedCameraParams(std::vector<CameraParams> & cameras) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716722"></a>

## cv::detail::BundleAdjusterReproj::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 253 · prototype

```
void cv::detail::BundleAdjusterReproj::calcError(Mat & err)
```

Реализация для этой записи пока не установлена.

<a id="sym-716723"></a>

## cv::detail::BundleAdjusterReproj::calcJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 254 · prototype

```
void cv::detail::BundleAdjusterReproj::calcJacobian(Mat & jac)
```

Реализация для этой записи пока не установлена.

<a id="sym-716724"></a>

## cv::detail::BundleAdjusterRay::BundleAdjusterRay

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 268 · function

```
CV_WRAP cv::detail::BundleAdjusterRay::BundleAdjusterRay()
```

Границы Ctags · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-716725"></a>

## cv::detail::BundleAdjusterRay::setUpInitialCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 271 · prototype

```
void cv::detail::BundleAdjusterRay::setUpInitialCameraParams(const std::vector<CameraParams> & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-716726"></a>

## cv::detail::BundleAdjusterRay::obtainRefinedCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 272 · prototype

```
void cv::detail::BundleAdjusterRay::obtainRefinedCameraParams(std::vector<CameraParams> & cameras) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716727"></a>

## cv::detail::BundleAdjusterRay::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 273 · prototype

```
void cv::detail::BundleAdjusterRay::calcError(Mat & err)
```

Реализация для этой записи пока не установлена.

<a id="sym-716728"></a>

## cv::detail::BundleAdjusterRay::calcJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 274 · prototype

```
void cv::detail::BundleAdjusterRay::calcJacobian(Mat & jac)
```

Реализация для этой записи пока не установлена.

<a id="sym-716729"></a>

## cv::detail::BundleAdjusterAffine::BundleAdjusterAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 292 · function

```
CV_WRAP cv::detail::BundleAdjusterAffine::BundleAdjusterAffine()
```

Границы Ctags · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-716730"></a>

## cv::detail::BundleAdjusterAffine::setUpInitialCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 295 · prototype

```
void cv::detail::BundleAdjusterAffine::setUpInitialCameraParams(const std::vector<CameraParams> & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-716731"></a>

## cv::detail::BundleAdjusterAffine::obtainRefinedCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 296 · prototype

```
void cv::detail::BundleAdjusterAffine::obtainRefinedCameraParams(std::vector<CameraParams> & cameras) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716732"></a>

## cv::detail::BundleAdjusterAffine::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 297 · prototype

```
void cv::detail::BundleAdjusterAffine::calcError(Mat & err)
```

Реализация для этой записи пока не установлена.

<a id="sym-716733"></a>

## cv::detail::BundleAdjusterAffine::calcJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 298 · prototype

```
void cv::detail::BundleAdjusterAffine::calcJacobian(Mat & jac)
```

Реализация для этой записи пока не установлена.

<a id="sym-716734"></a>

## cv::detail::BundleAdjusterAffinePartial::BundleAdjusterAffinePartial

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 316 · function

```
CV_WRAP cv::detail::BundleAdjusterAffinePartial::BundleAdjusterAffinePartial()
```

Границы Ctags · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-716735"></a>

## cv::detail::BundleAdjusterAffinePartial::setUpInitialCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 319 · prototype

```
void cv::detail::BundleAdjusterAffinePartial::setUpInitialCameraParams(const std::vector<CameraParams> & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-716736"></a>

## cv::detail::BundleAdjusterAffinePartial::obtainRefinedCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 320 · prototype

```
void cv::detail::BundleAdjusterAffinePartial::obtainRefinedCameraParams(std::vector<CameraParams> & cameras) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716737"></a>

## cv::detail::BundleAdjusterAffinePartial::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 321 · prototype

```
void cv::detail::BundleAdjusterAffinePartial::calcError(Mat & err)
```

Реализация для этой записи пока не установлена.

<a id="sym-716738"></a>

## cv::detail::BundleAdjusterAffinePartial::calcJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 322 · prototype

```
void cv::detail::BundleAdjusterAffinePartial::calcJacobian(Mat & jac)
```

Реализация для этой записи пока не установлена.

<a id="sym-716739"></a>

## cv::detail::autoDetectWaveCorrectKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 342 · prototype

```
CV_EXPORTS WaveCorrectKind cv::detail::autoDetectWaveCorrectKind(const std::vector<Mat> & rmats)
```

Реализация для этой записи пока не установлена.

<a id="sym-716740"></a>

## cv::detail::waveCorrect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 349 · prototype

```
void CV_EXPORTS_W cv::detail::waveCorrect(CV_IN_OUT std::vector<Mat> & rmats,WaveCorrectKind kind)
```

Комментарий исходника

```
@brief Tries to make panorama more horizontal (or vertical).

@param rmats Camera rotation matrices.
@param kind Correction kind, see detail::WaveCorrectKind.
```

<a id="sym-716741"></a>

## cv::detail::matchesGraphAsString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 356 · prototype

```
String CV_EXPORTS_W cv::detail::matchesGraphAsString(std::vector<String> & pathes,std::vector<MatchesInfo> & pairwise_matches,float conf_threshold)
```

Комментарий исходника

```
Returns matches graph representation in DOT language
```

<a id="sym-716742"></a>

## cv::detail::leaveBiggestComponent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 359 · prototype

```
CV_EXPORTS_W std::vector<int> cv::detail::leaveBiggestComponent(std::vector<ImageFeatures> & features,std::vector<MatchesInfo> & pairwise_matches,float conf_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-716743"></a>

## cv::detail::findMaxSpanningTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/motion_estimators.hpp, строка 364 · prototype

```
void CV_EXPORTS cv::detail::findMaxSpanningTree(int num_images,const std::vector<MatchesInfo> & pairwise_matches,Graph & span_tree,std::vector<int> & centers)
```

Реализация для этой записи пока не установлена.

<a id="sym-716744"></a>

## cv::detail::SeamFinder::~SeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 61 · function

```
CV_WRAP cv::detail::SeamFinder::~SeamFinder()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-716745"></a>

## cv::detail::SeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 69 · prototype

```
CV_WRAP void cv::detail::SeamFinder::find(const std::vector<UMat> & src,const std::vector<Point> & corners,CV_IN_OUT std::vector<UMat> & masks)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716746"></a>

## cv::detail::SeamFinder::createDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 71 · prototype

```
CV_WRAP Ptr<SeamFinder> cv::detail::SeamFinder::createDefault(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-716747"></a>

## cv::detail::NoSeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 79 · function

```
CV_WRAP void cv::detail::NoSeamFinder::find(const std::vector<UMat> &,const std::vector<Point> &,CV_IN_OUT std::vector<UMat> &)
```

Границы Ctags · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-716748"></a>

## cv::detail::PairwiseSeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 87 · prototype

```
CV_WRAP void cv::detail::PairwiseSeamFinder::find(const std::vector<UMat> & src,const std::vector<Point> & corners,CV_IN_OUT std::vector<UMat> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716749"></a>

## cv::detail::PairwiseSeamFinder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 91 · prototype

```
void cv::detail::PairwiseSeamFinder::run()
```

Реализация для этой записи пока не установлена.

<a id="sym-716750"></a>

## cv::detail::PairwiseSeamFinder::findInPair

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 98 · prototype

```
void cv::detail::PairwiseSeamFinder::findInPair(size_t first,size_t second,Rect roi)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716751"></a>

## cv::detail::VoronoiSeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 111 · prototype

```
CV_WRAP void cv::detail::VoronoiSeamFinder::find(const std::vector<UMat> & src,const std::vector<Point> & corners,CV_IN_OUT std::vector<UMat> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716752"></a>

## cv::detail::VoronoiSeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 113 · prototype

```
void cv::detail::VoronoiSeamFinder::find(const std::vector<Size> & size,const std::vector<Point> & corners,std::vector<UMat> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716753"></a>

## cv::detail::VoronoiSeamFinder::findInPair

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 116 · prototype

```
void cv::detail::VoronoiSeamFinder::findInPair(size_t first,size_t second,Rect roi)
```

Реализация для этой записи пока не установлена.

<a id="sym-716754"></a>

## cv::detail::DpSeamFinder::DpSeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 125 · prototype

```
cv::detail::DpSeamFinder::DpSeamFinder(CostFunction costFunc=COLOR)
```

Реализация для этой записи пока не установлена.

<a id="sym-716755"></a>

## cv::detail::DpSeamFinder::DpSeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 126 · prototype

```
CV_WRAP cv::detail::DpSeamFinder::DpSeamFinder(String costFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-716756"></a>

## cv::detail::DpSeamFinder::costFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 128 · function

```
CostFunction cv::detail::DpSeamFinder::costFunction() const
```

AST · строки 128–128

```
128 Возвращает costFunc_
```

<a id="sym-716757"></a>

## cv::detail::DpSeamFinder::setCostFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 129 · function

```
void cv::detail::DpSeamFinder::setCostFunction(CostFunction val)
```

Выполняет присваивание costFunc_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в costFunc_ значение val
```

<a id="sym-716758"></a>

## cv::detail::DpSeamFinder::setCostFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 130 · prototype

```
CV_WRAP void cv::detail::DpSeamFinder::setCostFunction(String val)
```

Реализация для этой записи пока не установлена.

<a id="sym-716759"></a>

## cv::detail::DpSeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 132 · prototype

```
void cv::detail::DpSeamFinder::find(const std::vector<UMat> & src,const std::vector<Point> & corners,std::vector<UMat> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716760"></a>

## cv::detail::DpSeamFinder::ImagePairLess::ImagePairLess

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 146 · function

```
cv::detail::DpSeamFinder::ImagePairLess::ImagePairLess(const std::vector<Mat> & images,const std::vector<Point> & corners)
```

AST · строки 146–147

```
147 Инициализирует — : src_(&images[0]), corners_(&corners[0])
147 Пустое тело функции.
```

<a id="sym-716761"></a>

## cv::detail::DpSeamFinder::ImagePairLess::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 149 · function

```
bool cv::detail::DpSeamFinder::ImagePairLess::operator () (const std::pair<size_t,size_t> & l,const std::pair<size_t,size_t> & r) const
```

AST · строки 149–160

```
151 Объявляет — Point c1 = corners_[l.first] + Point(src_[l.first].cols / 2, src_[l.first].rows / 2);
152 Объявляет — Point c2 = corners_[l.second] + Point(src_[l.second].cols / 2, src_[l.second].rows / 2);
153 Объявляет — int d1 = (c1 - c2).dot(c1 - c2);
155 Записывает в c1 значение corners_[r.first] + Point(src_[r.first].cols / 2, src_[r.first].rows / 2)
156 Записывает в c2 значение corners_[r.second] + Point(src_[r.second].cols / 2, src_[r.second].rows / 2)
157 Объявляет — int d2 = (c1 - c2).dot(c1 - c2);
159 Возвращает d1 < d2
```

<a id="sym-716762"></a>

## cv::detail::DpSeamFinder::ClosePoints::ClosePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 170 · function

```
cv::detail::DpSeamFinder::ClosePoints::ClosePoints(int minDist)
```

AST · строки 170–170

```
170 Инициализирует — : minDist_(minDist)
170 Пустое тело функции.
```

<a id="sym-716763"></a>

## cv::detail::DpSeamFinder::ClosePoints::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 172 · function

```
bool cv::detail::DpSeamFinder::ClosePoints::operator () (const Point & p1,const Point & p2) const
```

AST · строки 172–176

```
174 Объявляет — int dist2 = (p1.x-p2.x) * (p1.x-p2.x) + (p1.y-p2.y) * (p1.y-p2.y);
175 Возвращает dist2 < minDist_ * minDist_
```

<a id="sym-716764"></a>

## cv::detail::DpSeamFinder::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 182 · prototype

```
void cv::detail::DpSeamFinder::process(const Mat & image1,const Mat & image2,Point tl1,Point tl2,Mat & mask1,Mat & mask2)
```

Реализация для этой записи пока не установлена.

<a id="sym-716765"></a>

## cv::detail::DpSeamFinder::findComponents

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 185 · prototype

```
void cv::detail::DpSeamFinder::findComponents()
```

Реализация для этой записи пока не установлена.

<a id="sym-716766"></a>

## cv::detail::DpSeamFinder::findEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 187 · prototype

```
void cv::detail::DpSeamFinder::findEdges()
```

Реализация для этой записи пока не установлена.

<a id="sym-716767"></a>

## cv::detail::DpSeamFinder::resolveConflicts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 189 · prototype

```
void cv::detail::DpSeamFinder::resolveConflicts(const Mat & image1,const Mat & image2,Point tl1,Point tl2,Mat & mask1,Mat & mask2)
```

Реализация для этой записи пока не установлена.

<a id="sym-716768"></a>

## cv::detail::DpSeamFinder::computeGradients

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 192 · prototype

```
void cv::detail::DpSeamFinder::computeGradients(const Mat & image1,const Mat & image2)
```

Реализация для этой записи пока не установлена.

<a id="sym-716769"></a>

## cv::detail::DpSeamFinder::hasOnlyOneNeighbor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 194 · prototype

```
bool cv::detail::DpSeamFinder::hasOnlyOneNeighbor(int comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-716770"></a>

## cv::detail::DpSeamFinder::closeToContour

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 196 · prototype

```
bool cv::detail::DpSeamFinder::closeToContour(int y,int x,const Mat_<uchar> & contourMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-716771"></a>

## cv::detail::DpSeamFinder::getSeamTips

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 198 · prototype

```
bool cv::detail::DpSeamFinder::getSeamTips(int comp1,int comp2,Point & p1,Point & p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-716772"></a>

## cv::detail::DpSeamFinder::computeCosts

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 200 · prototype

```
void cv::detail::DpSeamFinder::computeCosts(const Mat & image1,const Mat & image2,Point tl1,Point tl2,int comp,Mat_<float> & costV,Mat_<float> & costH)
```

Реализация для этой записи пока не установлена.

<a id="sym-716773"></a>

## cv::detail::DpSeamFinder::estimateSeam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 204 · prototype

```
bool cv::detail::DpSeamFinder::estimateSeam(const Mat & image1,const Mat & image2,Point tl1,Point tl2,int comp,Point p1,Point p2,std::vector<Point> & seam,bool & isHorizontal)
```

Реализация для этой записи пока не установлена.

<a id="sym-716774"></a>

## cv::detail::DpSeamFinder::updateLabelsUsingSeam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 208 · prototype

```
void cv::detail::DpSeamFinder::updateLabelsUsingSeam(int comp1,int comp2,const std::vector<Point> & seam,bool isHorizontalSeam)
```

Реализация для этой записи пока не установлена.

<a id="sym-716775"></a>

## cv::detail::GraphCutSeamFinder::GraphCutSeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 243 · prototype

```
cv::detail::GraphCutSeamFinder::GraphCutSeamFinder(int cost_type=COST_COLOR_GRAD,float terminal_cost=10000.f,float bad_region_penalty=1000.f)
```

Вхождение вызова · строки 243–244

```
243 В теле другой функции вызывается GraphCutSeamFinder(int cost_type = COST_COLOR_GRAD, float terminal_cost = 10000.f, float bad_region_penalty = 1000.f). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716776"></a>

## cv::detail::GraphCutSeamFinder::GraphCutSeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 245 · prototype

```
CV_WRAP cv::detail::GraphCutSeamFinder::GraphCutSeamFinder(String cost_type,float terminal_cost=10000.f,float bad_region_penalty=1000.f)
```

Реализация для этой записи пока не установлена.

<a id="sym-716777"></a>

## cv::detail::GraphCutSeamFinder::~GraphCutSeamFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 248 · prototype

```
cv::detail::GraphCutSeamFinder::~GraphCutSeamFinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-716778"></a>

## cv::detail::GraphCutSeamFinder::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 250 · prototype

```
CV_WRAP void cv::detail::GraphCutSeamFinder::find(const std::vector<UMat> & src,const std::vector<Point> & corners,std::vector<UMat> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716779"></a>

## cv::detail::GraphCutSeamFinderGpu::GraphCutSeamFinderGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 264 · function

```
cv::detail::GraphCutSeamFinderGpu::GraphCutSeamFinderGpu(int cost_type=COST_COLOR_GRAD,float terminal_cost=10000.f,float bad_region_penalty=1000.f)
```

AST · строки 264–267

```
266 Инициализирует — : cost_type_(cost_type), terminal_cost_(terminal_cost), bad_region_penalty_(bad_region_penalty)
267 Пустое тело функции.
```

<a id="sym-716780"></a>

## cv::detail::GraphCutSeamFinderGpu::find

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 269 · prototype

```
void cv::detail::GraphCutSeamFinderGpu::find(const std::vector<cv::UMat> & src,const std::vector<cv::Point> & corners,std::vector<cv::UMat> & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-716781"></a>

## cv::detail::GraphCutSeamFinderGpu::findInPair

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 271 · prototype

```
void cv::detail::GraphCutSeamFinderGpu::findInPair(size_t first,size_t second,Rect roi)
```

Реализация для этой записи пока не установлена.

<a id="sym-716782"></a>

## cv::detail::GraphCutSeamFinderGpu::setGraphWeightsColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 274 · prototype

```
void cv::detail::GraphCutSeamFinderGpu::setGraphWeightsColor(const cv::Mat & img1,const cv::Mat & img2,const cv::Mat & mask1,const cv::Mat & mask2,cv::Mat & terminals,cv::Mat & leftT,cv::Mat & rightT,cv::Mat & top,cv::Mat & bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-716783"></a>

## cv::detail::GraphCutSeamFinderGpu::setGraphWeightsColorGrad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/seam_finders.hpp, строка 276 · prototype

```
void cv::detail::GraphCutSeamFinderGpu::setGraphWeightsColorGrad(const cv::Mat & img1,const cv::Mat & img2,const cv::Mat & dx1,const cv::Mat & dx2,const cv::Mat & dy1,const cv::Mat & dy2,const cv::Mat & mask1,const cv::Mat & mask2,cv::Mat & terminals,cv::Mat & leftT,cv::Mat & rightT,cv::Mat & top,cv::Mat & bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-716784"></a>

## cv::detail::Timelapser::~Timelapser

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 63 · function

```
cv::detail::Timelapser::~Timelapser()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-716785"></a>

## cv::detail::Timelapser::createDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 65 · prototype

```
CV_WRAP Ptr<Timelapser> cv::detail::Timelapser::createDefault(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-716786"></a>

## cv::detail::Timelapser::initialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 67 · prototype

```
CV_WRAP void cv::detail::Timelapser::initialize(const std::vector<Point> & corners,const std::vector<Size> & sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-716787"></a>

## cv::detail::Timelapser::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 68 · prototype

```
CV_WRAP void cv::detail::Timelapser::process(InputArray img,InputArray mask,Point tl)
```

Реализация для этой записи пока не установлена.

<a id="sym-716788"></a>

## cv::detail::Timelapser::getDst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 69 · function

```
CV_WRAP const UMat & cv::detail::Timelapser::getDst()
```

Границы Ctags · строки 69–69

```
69 Возвращает dst_
```

<a id="sym-716789"></a>

## cv::detail::Timelapser::test_point

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 73 · prototype

```
bool cv::detail::Timelapser::test_point(Point pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-716790"></a>

## cv::detail::TimelapserCrop::initialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/timelapsers.hpp, строка 83 · prototype

```
void cv::detail::TimelapserCrop::initialize(const std::vector<Point> & corners,const std::vector<Size> & sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-716791"></a>

## cv::detail::DisjointSets::DisjointSets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 58 · function

```
cv::detail::DisjointSets::DisjointSets(int elem_count=0)
```

Передаёт управление createOneElemSets с аргументами elem_count. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает createOneElemSets(elem_count)
```

<a id="sym-716792"></a>

## cv::detail::DisjointSets::createOneElemSets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 60 · prototype

```
void cv::detail::DisjointSets::createOneElemSets(int elem_count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-0717.md#sym-716791)

<a id="sym-716793"></a>

## cv::detail::DisjointSets::findSetByElem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 61 · prototype

```
int cv::detail::DisjointSets::findSetByElem(int elem)
```

Реализация для этой записи пока не установлена.

<a id="sym-716794"></a>

## cv::detail::DisjointSets::mergeSets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 62 · prototype

```
int cv::detail::DisjointSets::mergeSets(int set1,int set2)
```

Реализация для этой записи пока не установлена.

<a id="sym-716795"></a>

## cv::detail::GraphEdge::GraphEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 74 · prototype

```
cv::detail::GraphEdge::GraphEdge(int from,int to,float weight)
```

[Разбор связанной реализации](symbols-0717.md#sym-716798)

<a id="sym-716796"></a>

## cv::detail::GraphEdge::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 75 · function

```
bool cv::detail::GraphEdge::operator <(const GraphEdge & other) const
```

Результат определяет оператор < для левого операнда weight и правого операнда other.weight.

AST · строки 75–75

```
75 Возвращает weight < other.weight
```

<a id="sym-716797"></a>

## cv::detail::GraphEdge::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 76 · function

```
bool cv::detail::GraphEdge::operator >(const GraphEdge & other) const
```

Результат определяет оператор > для левого операнда weight и правого операнда other.weight.

AST · строки 76–76

```
76 Возвращает weight > other.weight
```

<a id="sym-716798"></a>

## cv::detail::GraphEdge::GraphEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 82 · function

```
cv::detail::GraphEdge::GraphEdge(int _from,int _to,float _weight)
```

AST · строки 82–82

```
82 Инициализирует — : from(_from), to(_to), weight(_weight)
82 Пустое тело функции.
```

<a id="sym-716799"></a>

## cv::detail::Graph::Graph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 88 · function

```
cv::detail::Graph::Graph(int num_vertices=0)
```

Передаёт управление create с аргументами num_vertices. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает create(num_vertices)
```

<a id="sym-716800"></a>

## cv::detail::Graph::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 89 · function

```
void cv::detail::Graph::create(int num_vertices)
```

AST · строки 89–89

```
89 Вызывает edges_.assign(num_vertices, std::list<GraphEdge>())
```

<a id="sym-716801"></a>

## cv::detail::Graph::numVertices

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 90 · function

```
int cv::detail::Graph::numVertices() const
```

AST · строки 90–90

```
90 Возвращает static_cast<int>(edges_.size())
```

<a id="sym-716802"></a>

## cv::detail::Graph::addEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 91 · prototype

```
void cv::detail::Graph::addEdge(int from,int to,float weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-716803"></a>

## cv::detail::Graph::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 92 · prototype

```
B cv::detail::Graph::forEach(B body) const
```

[Разбор связанной реализации](symbols-0717.md#sym-716812)

<a id="sym-716804"></a>

## cv::detail::Graph::walkBreadthFirst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 93 · prototype

```
B cv::detail::Graph::walkBreadthFirst(int from,B body) const
```

[Разбор связанной реализации](symbols-0717.md#sym-716813)

<a id="sym-716805"></a>

## cv::detail::overlapRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 103 · prototype

```
CV_EXPORTS_W bool cv::detail::overlapRoi(Point tl1,Point tl2,Size sz1,Size sz2,Rect & roi)
```

Реализация для этой записи пока не установлена.

<a id="sym-716806"></a>

## cv::detail::resultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 104 · prototype

```
CV_EXPORTS_W Rect cv::detail::resultRoi(const std::vector<Point> & corners,const std::vector<UMat> & images)
```

Реализация для этой записи пока не установлена.

<a id="sym-716807"></a>

## cv::detail::resultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 105 · prototype

```
CV_EXPORTS_W Rect cv::detail::resultRoi(const std::vector<Point> & corners,const std::vector<Size> & sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-716808"></a>

## cv::detail::resultRoiIntersection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 106 · prototype

```
CV_EXPORTS_W Rect cv::detail::resultRoiIntersection(const std::vector<Point> & corners,const std::vector<Size> & sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-716809"></a>

## cv::detail::resultTl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 107 · prototype

```
CV_EXPORTS_W Point cv::detail::resultTl(const std::vector<Point> & corners)
```

Реализация для этой записи пока не установлена.

<a id="sym-716810"></a>

## cv::detail::selectRandomSubset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 110 · prototype

```
CV_EXPORTS_W void cv::detail::selectRandomSubset(int count,int size,std::vector<int> & subset)
```

Комментарий исходника

```
Returns random 'count' element subset of the {0,1,...,size-1} set
```

<a id="sym-716811"></a>

## cv::detail::stitchingLogLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util.hpp, строка 112 · prototype

```
CV_EXPORTS_W int & cv::detail::stitchingLogLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-716812"></a>

## cv::detail::Graph::forEach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 56 · function

```
B cv::detail::Graph::forEach(B body) const
```

AST · строки 56–65

```
58 Цикл — for (int i = 0; i < numVertices(); ++i)
60   Объявляет — std::list<GraphEdge>::const_iterator edge = edges_[i].begin();
61   Цикл — for (; edge != edges_[i].end(); ++edge)
62     Вызывает body(*edge)
64 Возвращает body
```

<a id="sym-716813"></a>

## cv::detail::Graph::walkBreadthFirst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 69 · function

```
B cv::detail::Graph::walkBreadthFirst(int from,B body) const
```

AST · строки 69–95

```
71 Объявляет — std::vector<bool> was(numVertices(), false);
72 Объявляет — std::queue<int> vertices;
74 Записывает в was[from] значение true
75 Вызывает vertices.push(from)
77 Цикл с условием — while (!vertices.empty())
79   Объявляет — int vertex = vertices.front();
80   Вызывает vertices.pop()
82   Объявляет — std::list<GraphEdge>::const_iterator edge = edges_[vertex].begin();
83   Цикл — for (; edge != edges_[vertex].end(); ++edge)
85     Если (!was[edge->to])
87       Вызывает body(*edge)
88       Записывает в was[edge->to] значение true
89       Вызывает vertices.push(edge->to)
94 Возвращает body
```

<a id="sym-716814"></a>

## cv::detail::normL2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 102 · function

```
float cv::detail::normL2(const Point3f & a)
```

AST · строки 102–105

```
104 Возвращает a.x * a.x + a.y * a.y + a.z * a.z
```

<a id="sym-716815"></a>

## cv::detail::normL2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 109 · function

```
float cv::detail::normL2(const Point3f & a,const Point3f & b)
```

Возвращает результат normL2 с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает normL2(a - b)
```

<a id="sym-716816"></a>

## cv::detail::normL2sq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 116 · function

```
double cv::detail::normL2sq(const Mat & r)
```

Возвращает результат r.dot с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает r.dot(r)
```

<a id="sym-716817"></a>

## cv::detail::sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 122 · function

```
int cv::detail::sqr(int x)
```

AST · строки 122–122

```
122 Возвращает x * x
```

<a id="sym-716818"></a>

## cv::detail::sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 123 · function

```
float cv::detail::sqr(float x)
```

AST · строки 123–123

```
123 Возвращает x * x
```

<a id="sym-716819"></a>

## cv::detail::sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/util_inl.hpp, строка 124 · function

```
double cv::detail::sqr(double x)
```

AST · строки 124–124

```
124 Возвращает x * x
```

<a id="sym-716820"></a>

## cv::detail::RotationWarper::~RotationWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 62 · function

```
cv::detail::RotationWarper::~RotationWarper()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-716821"></a>

## cv::detail::RotationWarper::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 71 · prototype

```
Point2f cv::detail::RotationWarper::warpPoint(const Point2f & pt,InputArray K,InputArray R)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716822"></a>

## cv::detail::RotationWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 81 · function

```
Point2f cv::detail::RotationWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

AST · строки 81–85

```
83 Вызывает CV_UNUSED(pt)
83 Вызывает CV_UNUSED(K)
83 Вызывает CV_UNUSED(R)
84 Вызывает CV_Error(Error::StsNotImplemented, "")
```

<a id="sym-716823"></a>

## cv::detail::RotationWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 87 · prototype

```
Point2f cv::detail::RotationWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

[Разбор связанной реализации](symbols-0717.md#sym-716822)

<a id="sym-716824"></a>

## cv::detail::RotationWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 99 · prototype

```
Rect cv::detail::RotationWarper::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716825"></a>

## cv::detail::RotationWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 111 · prototype

```
Point cv::detail::RotationWarper::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,CV_OUT OutputArray dst)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716826"></a>

## cv::detail::RotationWarper::warpBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 124 · prototype

```
void cv::detail::RotationWarper::warpBackward(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,Size dst_size,CV_OUT OutputArray dst)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716827"></a>

## cv::detail::RotationWarper::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 133 · prototype

```
Rect cv::detail::RotationWarper::warpRoi(Size src_size,InputArray K,InputArray R)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716828"></a>

## cv::detail::RotationWarper::getScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 135 · function

```
float cv::detail::RotationWarper::getScale() const
```

AST · строки 135–135

```
135 Возвращает 1.f
```

<a id="sym-716829"></a>

## cv::detail::RotationWarper::setScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 136 · function

```
void cv::detail::RotationWarper::setScale(float)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-716830"></a>

## cv::detail::ProjectorBase::setCameraParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 143 · prototype

```
void cv::detail::ProjectorBase::setCameraParams(InputArray K=Mat::eye (3,3,CV_32F),InputArray R=Mat::eye (3,3,CV_32F),InputArray T=Mat::zeros (3,1,CV_32F))
```

Реализация для этой записи пока не установлена.

<a id="sym-716831"></a>

## cv::detail::RotationWarperBase::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 161 · prototype

```
Point2f cv::detail::RotationWarperBase::warpPoint(const Point2f & pt,InputArray K,InputArray R)
```

[Разбор связанной реализации](symbols-0717.md#sym-716929)

<a id="sym-716832"></a>

## cv::detail::RotationWarperBase::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 163 · prototype

```
Point2f cv::detail::RotationWarperBase::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

[Разбор связанной реализации](symbols-0717.md#sym-716930)

<a id="sym-716833"></a>

## cv::detail::RotationWarperBase::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 165 · prototype

```
Rect cv::detail::RotationWarperBase::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

[Разбор связанной реализации](symbols-0717.md#sym-716931)

<a id="sym-716834"></a>

## cv::detail::RotationWarperBase::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 167 · prototype

```
Point cv::detail::RotationWarperBase::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

[Разбор связанной реализации](symbols-0717.md#sym-716932)

<a id="sym-716835"></a>

## cv::detail::RotationWarperBase::warpBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 170 · prototype

```
void cv::detail::RotationWarperBase::warpBackward(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,Size dst_size,OutputArray dst)
```

[Разбор связанной реализации](symbols-0717.md#sym-716933)

<a id="sym-716836"></a>

## cv::detail::RotationWarperBase::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 173 · prototype

```
Rect cv::detail::RotationWarperBase::warpRoi(Size src_size,InputArray K,InputArray R)
```

[Разбор связанной реализации](symbols-0717.md#sym-716934)

<a id="sym-716837"></a>

## cv::detail::RotationWarperBase::getScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 175 · function

```
float cv::detail::RotationWarperBase::getScale() const
```

AST · строки 175–175

```
175 Возвращает projector_.scale
```

<a id="sym-716838"></a>

## cv::detail::RotationWarperBase::setScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 176 · function

```
void cv::detail::RotationWarperBase::setScale(float val)
```

Выполняет присваивание projector_.scale из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в projector_.scale значение val
```

<a id="sym-716839"></a>

## cv::detail::RotationWarperBase::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 181 · prototype

```
void cv::detail::RotationWarperBase::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

[Разбор связанной реализации](symbols-0717.md#sym-716935)

Комментарий исходника

```
Detects ROI of the destination image. It's correct for any projection.
```

<a id="sym-716840"></a>

## cv::detail::RotationWarperBase::detectResultRoiByBorder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 185 · prototype

```
void cv::detail::RotationWarperBase::detectResultRoiByBorder(Size src_size,Point & dst_tl,Point & dst_br)
```

[Разбор связанной реализации](symbols-0717.md#sym-716936)

Комментарий исходника

```
Detects ROI of the destination image by walking over image border.
Correctness for any projection isn't guaranteed.
```

<a id="sym-716841"></a>

## cv::detail::PlaneProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 193 · prototype

```
void cv::detail::PlaneProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716937)

<a id="sym-716842"></a>

## cv::detail::PlaneProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 194 · prototype

```
void cv::detail::PlaneProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716938)

<a id="sym-716843"></a>

## cv::detail::PlaneWarper::PlaneWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 206 · function

```
cv::detail::PlaneWarper::PlaneWarper(float scale=1.f)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в projector_.scale значение scale
```

<a id="sym-716844"></a>

## cv::detail::PlaneWarper::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 208 · prototype

```
Point2f cv::detail::PlaneWarper::warpPoint(const Point2f & pt,InputArray K,InputArray R)
```

Реализация для этой записи пока не установлена.

<a id="sym-716845"></a>

## cv::detail::PlaneWarper::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 209 · prototype

```
Point2f cv::detail::PlaneWarper::warpPoint(const Point2f & pt,InputArray K,InputArray R,InputArray T)
```

Реализация для этой записи пока не установлена.

<a id="sym-716846"></a>

## cv::detail::PlaneWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 211 · prototype

```
Point2f cv::detail::PlaneWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

Реализация для этой записи пока не установлена.

<a id="sym-716847"></a>

## cv::detail::PlaneWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 212 · prototype

```
Point2f cv::detail::PlaneWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray R,InputArray T)
```

Реализация для этой записи пока не установлена.

<a id="sym-716848"></a>

## cv::detail::PlaneWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 214 · prototype

```
Rect cv::detail::PlaneWarper::buildMaps(Size src_size,InputArray K,InputArray R,InputArray T,CV_OUT OutputArray xmap,CV_OUT OutputArray ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716849"></a>

## cv::detail::PlaneWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 215 · prototype

```
Rect cv::detail::PlaneWarper::buildMaps(Size src_size,InputArray K,InputArray R,CV_OUT OutputArray xmap,CV_OUT OutputArray ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716850"></a>

## cv::detail::PlaneWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 217 · prototype

```
Point cv::detail::PlaneWarper::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,CV_OUT OutputArray dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716851"></a>

## cv::detail::PlaneWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 219 · prototype

```
Point cv::detail::PlaneWarper::warp(InputArray src,InputArray K,InputArray R,InputArray T,int interp_mode,int border_mode,CV_OUT OutputArray dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716852"></a>

## cv::detail::PlaneWarper::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 222 · prototype

```
Rect cv::detail::PlaneWarper::warpRoi(Size src_size,InputArray K,InputArray R)
```

Реализация для этой записи пока не установлена.

<a id="sym-716853"></a>

## cv::detail::PlaneWarper::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 223 · prototype

```
Rect cv::detail::PlaneWarper::warpRoi(Size src_size,InputArray K,InputArray R,InputArray T)
```

Реализация для этой записи пока не установлена.

<a id="sym-716854"></a>

## cv::detail::PlaneWarper::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 226 · prototype

```
void cv::detail::PlaneWarper::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

Реализация для этой записи пока не установлена.

<a id="sym-716855"></a>

## cv::detail::AffineWarper::AffineWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 242 · function

```
cv::detail::AffineWarper::AffineWarper(float scale=1.f)
```

AST · строки 242–242

```
242 Инициализирует — : PlaneWarper(scale)
242 Пустое тело функции.
```

<a id="sym-716856"></a>

## cv::detail::AffineWarper::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 251 · prototype

```
Point2f cv::detail::AffineWarper::warpPoint(const Point2f & pt,InputArray K,InputArray H)
```

Комментарий исходника

```
@brief Projects the image point.

@param pt Source point
@param K Camera intrinsic parameters
@param H Camera extrinsic parameters
@return Projected point
```

<a id="sym-716857"></a>

## cv::detail::AffineWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 260 · prototype

```
Point2f cv::detail::AffineWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray H)
```

Комментарий исходника

```
@brief Projects the image point backward.

@param pt Projected point
@param K Camera intrinsic parameters
@param H Camera extrinsic parameters
@return Backward-projected point
```

<a id="sym-716858"></a>

## cv::detail::AffineWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 271 · prototype

```
Rect cv::detail::AffineWarper::buildMaps(Size src_size,InputArray K,InputArray H,OutputArray xmap,OutputArray ymap)
```

Комментарий исходника

```
@brief Builds the projection maps according to the given camera data.

@param src_size Source image size
@param K Camera intrinsic parameters
@param H Camera extrinsic parameters
@param xmap Projection map for the x axis
@param ymap Projection map for the y axis
@return Projected image minimum bounding box
```

<a id="sym-716859"></a>

## cv::detail::AffineWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 283 · prototype

```
Point cv::detail::AffineWarper::warp(InputArray src,InputArray K,InputArray H,int interp_mode,int border_mode,OutputArray dst)
```

Комментарий исходника

```
@brief Projects the image.

@param src Source image
@param K Camera intrinsic parameters
@param H Camera extrinsic parameters
@param interp_mode Interpolation mode
@param border_mode Border extrapolation mode
@param dst Projected image
@return Project image top-left corner
```

<a id="sym-716860"></a>

## cv::detail::AffineWarper::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 292 · prototype

```
Rect cv::detail::AffineWarper::warpRoi(Size src_size,InputArray K,InputArray H)
```

Комментарий исходника

```
@param src_size Source image bounding box
@param K Camera intrinsic parameters
@param H Camera extrinsic parameters
@return Projected image minimum bounding box
```

<a id="sym-716861"></a>

## cv::detail::AffineWarper::getRTfromHomogeneous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 298 · prototype

```
void cv::detail::AffineWarper::getRTfromHomogeneous(InputArray H,Mat & R,Mat & T)
```

Комментарий исходника

```
@brief Extracts rotation and translation matrices from matrix H representing
affine transformation in homogeneous coordinates
```

<a id="sym-716862"></a>

## cv::detail::SphericalProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 304 · prototype

```
CV_WRAP void cv::detail::SphericalProjector::mapForward(float x,float y,float & u,float & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-716863"></a>

## cv::detail::SphericalProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 305 · prototype

```
CV_WRAP void cv::detail::SphericalProjector::mapBackward(float u,float v,float & x,float & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-716864"></a>

## cv::detail::SphericalWarper::SphericalWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 323 · function

```
cv::detail::SphericalWarper::SphericalWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 323–323

```
323 Записывает в projector_.scale значение scale
```

<a id="sym-716865"></a>

## cv::detail::SphericalWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 325 · prototype

```
Rect cv::detail::SphericalWarper::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716866"></a>

## cv::detail::SphericalWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 326 · prototype

```
Point cv::detail::SphericalWarper::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716867"></a>

## cv::detail::SphericalWarper::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 328 · prototype

```
void cv::detail::SphericalWarper::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

Реализация для этой записи пока не установлена.

<a id="sym-716868"></a>

## cv::detail::CylindricalProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 334 · prototype

```
void cv::detail::CylindricalProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716941)

<a id="sym-716869"></a>

## cv::detail::CylindricalProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 335 · prototype

```
void cv::detail::CylindricalProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716942)

<a id="sym-716870"></a>

## cv::detail::CylindricalWarper::CylindricalWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 348 · function

```
cv::detail::CylindricalWarper::CylindricalWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–348

```
348 Записывает в projector_.scale значение scale
```

<a id="sym-716871"></a>

## cv::detail::CylindricalWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 350 · prototype

```
Rect cv::detail::CylindricalWarper::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716872"></a>

## cv::detail::CylindricalWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 351 · prototype

```
Point cv::detail::CylindricalWarper::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716873"></a>

## cv::detail::CylindricalWarper::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 353 · function

```
void cv::detail::CylindricalWarper::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

AST · строки 353–356

```
355 Вызывает RotationWarperBase<CylindricalProjector>::detectResultRoiByBorder(src_size, dst_tl, dst_br)
```

<a id="sym-716874"></a>

## cv::detail::FisheyeProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 362 · prototype

```
void cv::detail::FisheyeProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716943)

<a id="sym-716875"></a>

## cv::detail::FisheyeProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 363 · prototype

```
void cv::detail::FisheyeProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716944)

<a id="sym-716876"></a>

## cv::detail::FisheyeWarper::FisheyeWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 370 · function

```
cv::detail::FisheyeWarper::FisheyeWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в projector_.scale значение scale
```

<a id="sym-716877"></a>

## cv::detail::StereographicProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 376 · prototype

```
void cv::detail::StereographicProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716945)

<a id="sym-716878"></a>

## cv::detail::StereographicProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 377 · prototype

```
void cv::detail::StereographicProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716946)

<a id="sym-716879"></a>

## cv::detail::StereographicWarper::StereographicWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 384 · function

```
cv::detail::StereographicWarper::StereographicWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–384

```
384 Записывает в projector_.scale значение scale
```

<a id="sym-716880"></a>

## cv::detail::CompressedRectilinearProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 392 · prototype

```
void cv::detail::CompressedRectilinearProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716947)

<a id="sym-716881"></a>

## cv::detail::CompressedRectilinearProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 393 · prototype

```
void cv::detail::CompressedRectilinearProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716948)

<a id="sym-716882"></a>

## cv::detail::CompressedRectilinearWarper::CompressedRectilinearWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 400 · function

```
cv::detail::CompressedRectilinearWarper::CompressedRectilinearWarper(float scale,float A=1,float B=1)
```

AST · строки 400–405

```
402 Записывает в projector_.a значение A
403 Записывает в projector_.b значение B
404 Записывает в projector_.scale значение scale
```

<a id="sym-716883"></a>

## cv::detail::CompressedRectilinearPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 413 · prototype

```
void cv::detail::CompressedRectilinearPortraitProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716949)

<a id="sym-716884"></a>

## cv::detail::CompressedRectilinearPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 414 · prototype

```
void cv::detail::CompressedRectilinearPortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716950)

<a id="sym-716885"></a>

## cv::detail::CompressedRectilinearPortraitWarper::CompressedRectilinearPortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 421 · function

```
cv::detail::CompressedRectilinearPortraitWarper::CompressedRectilinearPortraitWarper(float scale,float A=1,float B=1)
```

AST · строки 421–426

```
423 Записывает в projector_.a значение A
424 Записывает в projector_.b значение B
425 Записывает в projector_.scale значение scale
```

<a id="sym-716886"></a>

## cv::detail::PaniniProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 434 · prototype

```
void cv::detail::PaniniProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716951)

<a id="sym-716887"></a>

## cv::detail::PaniniProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 435 · prototype

```
void cv::detail::PaniniProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716952)

<a id="sym-716888"></a>

## cv::detail::PaniniWarper::PaniniWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 442 · function

```
cv::detail::PaniniWarper::PaniniWarper(float scale,float A=1,float B=1)
```

AST · строки 442–447

```
444 Записывает в projector_.a значение A
445 Записывает в projector_.b значение B
446 Записывает в projector_.scale значение scale
```

<a id="sym-716889"></a>

## cv::detail::PaniniPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 455 · prototype

```
void cv::detail::PaniniPortraitProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716953)

<a id="sym-716890"></a>

## cv::detail::PaniniPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 456 · prototype

```
void cv::detail::PaniniPortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716954)

<a id="sym-716891"></a>

## cv::detail::PaniniPortraitWarper::PaniniPortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 463 · function

```
cv::detail::PaniniPortraitWarper::PaniniPortraitWarper(float scale,float A=1,float B=1)
```

AST · строки 463–468

```
465 Записывает в projector_.a значение A
466 Записывает в projector_.b значение B
467 Записывает в projector_.scale значение scale
```

<a id="sym-716892"></a>

## cv::detail::MercatorProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 475 · prototype

```
void cv::detail::MercatorProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716955)

<a id="sym-716893"></a>

## cv::detail::MercatorProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 476 · prototype

```
void cv::detail::MercatorProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716956)

<a id="sym-716894"></a>

## cv::detail::MercatorWarper::MercatorWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 483 · function

```
cv::detail::MercatorWarper::MercatorWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 483–483

```
483 Записывает в projector_.scale значение scale
```

<a id="sym-716895"></a>

## cv::detail::TransverseMercatorProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 489 · prototype

```
void cv::detail::TransverseMercatorProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716957)

<a id="sym-716896"></a>

## cv::detail::TransverseMercatorProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 490 · prototype

```
void cv::detail::TransverseMercatorProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716958)

<a id="sym-716897"></a>

## cv::detail::TransverseMercatorWarper::TransverseMercatorWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 497 · function

```
cv::detail::TransverseMercatorWarper::TransverseMercatorWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–497

```
497 Записывает в projector_.scale значение scale
```

<a id="sym-716898"></a>

## cv::detail::PlaneWarperGpu::PlaneWarperGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 504 · function

```
cv::detail::PlaneWarperGpu::PlaneWarperGpu(float scale=1.f)
```

AST · строки 504–504

```
504 Инициализирует — : PlaneWarper(scale)
504 Пустое тело функции.
```

<a id="sym-716899"></a>

## cv::detail::PlaneWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 506 · function

```
Rect cv::detail::PlaneWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

AST · строки 506–512

```
508 Объявляет — Rect result = buildMaps(src_size, K, R, d_xmap_, d_ymap_);
509 Вызывает d_xmap_.download(xmap)
510 Вызывает d_ymap_.download(ymap)
511 Возвращает result
```

<a id="sym-716900"></a>

## cv::detail::PlaneWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 514 · function

```
Rect cv::detail::PlaneWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,InputArray T,OutputArray xmap,OutputArray ymap)
```

AST · строки 514–520

```
516 Объявляет — Rect result = buildMaps(src_size, K, R, T, d_xmap_, d_ymap_);
517 Вызывает d_xmap_.download(xmap)
518 Вызывает d_ymap_.download(ymap)
519 Возвращает result
```

<a id="sym-716901"></a>

## cv::detail::PlaneWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 522 · function

```
Point cv::detail::PlaneWarperGpu::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

AST · строки 522–529

```
525 Вызывает d_src_.upload(src)
526 Объявляет — Point result = warp(d_src_, K, R, interp_mode, border_mode, d_dst_);
527 Вызывает d_dst_.download(dst)
528 Возвращает result
```

<a id="sym-716902"></a>

## cv::detail::PlaneWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 531 · function

```
Point cv::detail::PlaneWarperGpu::warp(InputArray src,InputArray K,InputArray R,InputArray T,int interp_mode,int border_mode,OutputArray dst)
```

AST · строки 531–538

```
534 Вызывает d_src_.upload(src)
535 Объявляет — Point result = warp(d_src_, K, R, T, interp_mode, border_mode, d_dst_);
536 Вызывает d_dst_.download(dst)
537 Возвращает result
```

<a id="sym-716903"></a>

## cv::detail::PlaneWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 540 · prototype

```
Rect cv::detail::PlaneWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,cuda::GpuMat & xmap,cuda::GpuMat & ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716904"></a>

## cv::detail::PlaneWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 542 · prototype

```
Rect cv::detail::PlaneWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,InputArray T,cuda::GpuMat & xmap,cuda::GpuMat & ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716905"></a>

## cv::detail::PlaneWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 544 · prototype

```
Point cv::detail::PlaneWarperGpu::warp(const cuda::GpuMat & src,InputArray K,InputArray R,int interp_mode,int border_mode,cuda::GpuMat & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716906"></a>

## cv::detail::PlaneWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 547 · prototype

```
Point cv::detail::PlaneWarperGpu::warp(const cuda::GpuMat & src,InputArray K,InputArray R,InputArray T,int interp_mode,int border_mode,cuda::GpuMat & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716907"></a>

## cv::detail::SphericalWarperGpu::SphericalWarperGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 558 · function

```
cv::detail::SphericalWarperGpu::SphericalWarperGpu(float scale)
```

AST · строки 558–558

```
558 Инициализирует — : SphericalWarper(scale)
558 Пустое тело функции.
```

<a id="sym-716908"></a>

## cv::detail::SphericalWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 560 · function

```
Rect cv::detail::SphericalWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

AST · строки 560–566

```
562 Объявляет — Rect result = buildMaps(src_size, K, R, d_xmap_, d_ymap_);
563 Вызывает d_xmap_.download(xmap)
564 Вызывает d_ymap_.download(ymap)
565 Возвращает result
```

<a id="sym-716909"></a>

## cv::detail::SphericalWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 568 · function

```
Point cv::detail::SphericalWarperGpu::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

AST · строки 568–575

```
571 Вызывает d_src_.upload(src)
572 Объявляет — Point result = warp(d_src_, K, R, interp_mode, border_mode, d_dst_);
573 Вызывает d_dst_.download(dst)
574 Возвращает result
```

<a id="sym-716910"></a>

## cv::detail::SphericalWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 577 · prototype

```
Rect cv::detail::SphericalWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,cuda::GpuMat & xmap,cuda::GpuMat & ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716911"></a>

## cv::detail::SphericalWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 579 · prototype

```
Point cv::detail::SphericalWarperGpu::warp(const cuda::GpuMat & src,InputArray K,InputArray R,int interp_mode,int border_mode,cuda::GpuMat & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716912"></a>

## cv::detail::CylindricalWarperGpu::CylindricalWarperGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 590 · function

```
cv::detail::CylindricalWarperGpu::CylindricalWarperGpu(float scale)
```

AST · строки 590–590

```
590 Инициализирует — : CylindricalWarper(scale)
590 Пустое тело функции.
```

<a id="sym-716913"></a>

## cv::detail::CylindricalWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 592 · function

```
Rect cv::detail::CylindricalWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

AST · строки 592–598

```
594 Объявляет — Rect result = buildMaps(src_size, K, R, d_xmap_, d_ymap_);
595 Вызывает d_xmap_.download(xmap)
596 Вызывает d_ymap_.download(ymap)
597 Возвращает result
```

<a id="sym-716914"></a>

## cv::detail::CylindricalWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 600 · function

```
Point cv::detail::CylindricalWarperGpu::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

AST · строки 600–607

```
603 Вызывает d_src_.upload(src)
604 Объявляет — Point result = warp(d_src_, K, R, interp_mode, border_mode, d_dst_);
605 Вызывает d_dst_.download(dst)
606 Возвращает result
```

<a id="sym-716915"></a>

## cv::detail::CylindricalWarperGpu::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 609 · prototype

```
Rect cv::detail::CylindricalWarperGpu::buildMaps(Size src_size,InputArray K,InputArray R,cuda::GpuMat & xmap,cuda::GpuMat & ymap)
```

Реализация для этой записи пока не установлена.

<a id="sym-716916"></a>

## cv::detail::CylindricalWarperGpu::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 611 · prototype

```
Point cv::detail::CylindricalWarperGpu::warp(const cuda::GpuMat & src,InputArray K,InputArray R,int interp_mode,int border_mode,cuda::GpuMat & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-716917"></a>

## cv::detail::SphericalPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 621 · prototype

```
void cv::detail::SphericalPortraitProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716959)

<a id="sym-716918"></a>

## cv::detail::SphericalPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 622 · prototype

```
void cv::detail::SphericalPortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716960)

<a id="sym-716919"></a>

## cv::detail::SphericalPortraitWarper::SphericalPortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 631 · function

```
cv::detail::SphericalPortraitWarper::SphericalPortraitWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 631–631

```
631 Записывает в projector_.scale значение scale
```

<a id="sym-716920"></a>

## cv::detail::SphericalPortraitWarper::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 634 · prototype

```
void cv::detail::SphericalPortraitWarper::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

Реализация для этой записи пока не установлена.

<a id="sym-716921"></a>

## cv::detail::CylindricalPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 639 · prototype

```
void cv::detail::CylindricalPortraitProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716961)

<a id="sym-716922"></a>

## cv::detail::CylindricalPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 640 · prototype

```
void cv::detail::CylindricalPortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716962)

<a id="sym-716923"></a>

## cv::detail::CylindricalPortraitWarper::CylindricalPortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 647 · function

```
cv::detail::CylindricalPortraitWarper::CylindricalPortraitWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 647–647

```
647 Записывает в projector_.scale значение scale
```

<a id="sym-716924"></a>

## cv::detail::CylindricalPortraitWarper::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 650 · function

```
void cv::detail::CylindricalPortraitWarper::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

AST · строки 650–653

```
652 Вызывает RotationWarperBase<CylindricalPortraitProjector>::detectResultRoiByBorder(src_size, dst_tl, dst_br)
```

<a id="sym-716925"></a>

## cv::detail::PlanePortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 658 · prototype

```
void cv::detail::PlanePortraitProjector::mapForward(float x,float y,float & u,float & v)
```

[Разбор связанной реализации](symbols-0717.md#sym-716963)

<a id="sym-716926"></a>

## cv::detail::PlanePortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 659 · prototype

```
void cv::detail::PlanePortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

[Разбор связанной реализации](symbols-0717.md#sym-716964)

<a id="sym-716927"></a>

## cv::detail::PlanePortraitWarper::PlanePortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 666 · function

```
cv::detail::PlanePortraitWarper::PlanePortraitWarper(float scale)
```

Выполняет присваивание projector_.scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–666

```
666 Записывает в projector_.scale значение scale
```

<a id="sym-716928"></a>

## cv::detail::PlanePortraitWarper::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers.hpp, строка 669 · function

```
void cv::detail::PlanePortraitWarper::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

AST · строки 669–672

```
671 Вызывает RotationWarperBase<PlanePortraitProjector>::detectResultRoiByBorder(src_size, dst_tl, dst_br)
```

<a id="sym-716929"></a>

## cv::detail::RotationWarperBase::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 56 · function

```
Point2f cv::detail::RotationWarperBase::warpPoint(const Point2f & pt,InputArray K,InputArray R)
```

AST · строки 56–62

```
58 Вызывает projector_.setCameraParams(K, R)
59 Объявляет — Point2f uv;
60 Вызывает projector_.mapForward(pt.x, pt.y, uv.x, uv.y)
61 Возвращает uv
```

<a id="sym-716930"></a>

## cv::detail::RotationWarperBase::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 65 · function

```
Point2f cv::detail::RotationWarperBase::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

AST · строки 65–71

```
67 Вызывает projector_.setCameraParams(K, R)
68 Объявляет — Point2f xy;
69 Вызывает projector_.mapBackward(pt.x, pt.y, xy.x, xy.y)
70 Возвращает xy
```

<a id="sym-716931"></a>

## cv::detail::RotationWarperBase::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 74 · function

```
Rect cv::detail::RotationWarperBase::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray _xmap,OutputArray _ymap)
```

AST · строки 74–98

```
76 Вызывает projector_.setCameraParams(K, R)
78 Объявляет — Point dst_tl, dst_br;
79 Вызывает detectResultRoi(src_size, dst_tl, dst_br)
81 Вызывает _xmap.create(dst_br.y - dst_tl.y + 1, dst_br.x - dst_tl.x + 1, CV_32F)
82 Вызывает _ymap.create(dst_br.y - dst_tl.y + 1, dst_br.x - dst_tl.x + 1, CV_32F)
84 Объявляет — Mat xmap = _xmap.getMat(), ymap = _ymap.getMat();
86 Объявляет — float x, y;
87 Цикл — for (int v = dst_tl.y; v <= dst_br.y; ++v)
89   Цикл — for (int u = dst_tl.x; u <= dst_br.x; ++u)
91     Вызывает projector_.mapBackward(static_cast<float>(u), static_cast<float>(v), x, y)
92     Записывает в xmap.at<float>(v - dst_tl.y, u - dst_tl.x) значение x
93     Записывает в ymap.at<float>(v - dst_tl.y, u - dst_tl.x) значение y
97 Возвращает Rect(dst_tl, dst_br)
```

<a id="sym-716932"></a>

## cv::detail::RotationWarperBase::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 102 · function

```
Point cv::detail::RotationWarperBase::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,OutputArray dst)
```

AST · строки 102–112

```
105 Объявляет — UMat xmap, ymap;
106 Объявляет — Rect dst_roi = buildMaps(src.size(), K, R, xmap, ymap);
108 Вызывает dst.create(dst_roi.height + 1, dst_roi.width + 1, src.type())
109 Вызывает remap(src, dst, xmap, ymap, interp_mode, border_mode)
111 Возвращает dst_roi.tl()
```

<a id="sym-716933"></a>

## cv::detail::RotationWarperBase::warpBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 116 · function

```
void cv::detail::RotationWarperBase::warpBackward(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,Size dst_size,OutputArray dst)
```

AST · строки 116–143

```
119 Вызывает projector_.setCameraParams(K, R)
121 Объявляет — Point src_tl, src_br;
122 Вызывает detectResultRoi(dst_size, src_tl, src_br)
124 Объявляет — Size size = src.size();
125 Вызывает CV_Assert(src_br.x - src_tl.x + 1 == size.width && src_br.y - src_tl.y + 1 == size.height)
127 Объявляет — Mat xmap(dst_size, CV_32F);
128 Объявляет — Mat ymap(dst_size, CV_32F);
130 Объявляет — float u, v;
131 Цикл — for (int y = 0; y < dst_size.height; ++y)
133   Цикл — for (int x = 0; x < dst_size.width; ++x)
135     Вызывает projector_.mapForward(static_cast<float>(x), static_cast<float>(y), u, v)
136     Записывает в xmap.at<float>(y, x) значение u - src_tl.x
137     Записывает в ymap.at<float>(y, x) значение v - src_tl.y
141 Вызывает dst.create(dst_size, src.type())
142 Вызывает remap(src, dst, xmap, ymap, interp_mode, border_mode)
```

<a id="sym-716934"></a>

## cv::detail::RotationWarperBase::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 147 · function

```
Rect cv::detail::RotationWarperBase::warpRoi(Size src_size,InputArray K,InputArray R)
```

AST · строки 147–155

```
149 Вызывает projector_.setCameraParams(K, R)
151 Объявляет — Point dst_tl, dst_br;
152 Вызывает detectResultRoi(src_size, dst_tl, dst_br)
154 Возвращает Rect(dst_tl, Point(dst_br.x + 1, dst_br.y + 1))
```

<a id="sym-716935"></a>

## cv::detail::RotationWarperBase::detectResultRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 159 · function

```
void cv::detail::RotationWarperBase::detectResultRoi(Size src_size,Point & dst_tl,Point & dst_br)
```

AST · строки 159–181

```
161 Объявляет — float tl_uf = (std::numeric_limits<float>::max)();
162 Объявляет — float tl_vf = (std::numeric_limits<float>::max)();
163 Объявляет — float br_uf = -(std::numeric_limits<float>::max)();
164 Объявляет — float br_vf = -(std::numeric_limits<float>::max)();
166 Объявляет — float u, v;
167 Цикл — for (int y = 0; y < src_size.height; ++y)
169   Цикл — for (int x = 0; x < src_size.width; ++x)
171     Вызывает projector_.mapForward(static_cast<float>(x), static_cast<float>(y), u, v)
172     Записывает в tl_uf значение (std::min)(tl_uf, u)
172     Записывает в tl_vf значение (std::min)(tl_vf, v)
173     Записывает в br_uf значение (std::max)(br_uf, u)
173     Записывает в br_vf значение (std::max)(br_vf, v)
177 Записывает в dst_tl.x значение static_cast<int>(tl_uf)
178 Записывает в dst_tl.y значение static_cast<int>(tl_vf)
179 Записывает в dst_br.x значение static_cast<int>(br_uf)
180 Записывает в dst_br.y значение static_cast<int>(br_vf)
```

<a id="sym-716936"></a>

## cv::detail::RotationWarperBase::detectResultRoiByBorder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 185 · function

```
void cv::detail::RotationWarperBase::detectResultRoiByBorder(Size src_size,Point & dst_tl,Point & dst_br)
```

AST · строки 185–218

```
187 Объявляет — float tl_uf = (std::numeric_limits<float>::max)();
188 Объявляет — float tl_vf = (std::numeric_limits<float>::max)();
189 Объявляет — float br_uf = -(std::numeric_limits<float>::max)();
190 Объявляет — float br_vf = -(std::numeric_limits<float>::max)();
192 Объявляет — float u, v;
193 Цикл — for (float x = 0; x < src_size.width; ++x)
195   Вызывает projector_.mapForward(static_cast<float>(x), 0, u, v)
196   Записывает в tl_uf значение (std::min)(tl_uf, u)
196   Записывает в tl_vf значение (std::min)(tl_vf, v)
197   Записывает в br_uf значение (std::max)(br_uf, u)
197   Записывает в br_vf значение (std::max)(br_vf, v)
199   Вызывает projector_.mapForward(static_cast<float>(x), static_cast<float>(src_size.height - 1), u, v)
200   Записывает в tl_uf значение (std::min)(tl_uf, u)
200   Записывает в tl_vf значение (std::min)(tl_vf, v)
201   Записывает в br_uf значение (std::max)(br_uf, u)
201   Записывает в br_vf значение (std::max)(br_vf, v)
203 Цикл — for (int y = 0; y < src_size.height; ++y)
205   Вызывает projector_.mapForward(0, static_cast<float>(y), u, v)
206   Записывает в tl_uf значение (std::min)(tl_uf, u)
206   Записывает в tl_vf значение (std::min)(tl_vf, v)
207   Записывает в br_uf значение (std::max)(br_uf, u)
207   Записывает в br_vf значение (std::max)(br_vf, v)
209   Вызывает projector_.mapForward(static_cast<float>(src_size.width - 1), static_cast<float>(y), u, v)
210   Записывает в tl_uf значение (std::min)(tl_uf, u)
210   Записывает в tl_vf значение (std::min)(tl_vf, v)
211   Записывает в br_uf значение (std::max)(br_uf, u)
211   Записывает в br_vf значение (std::max)(br_vf, v)
214 Записывает в dst_tl.x значение static_cast<int>(tl_uf)
215 Записывает в dst_tl.y значение static_cast<int>(tl_vf)
216 Записывает в dst_br.x значение static_cast<int>(br_uf)
217 Записывает в dst_br.y значение static_cast<int>(br_vf)
```

<a id="sym-716937"></a>

## cv::detail::PlaneProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 222 · function

```
void cv::detail::PlaneProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 222–233

```
224 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
225 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
226 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
228 Записывает в x_ значение t[0] + x_ / z_ * (1 - t[2])
229 Записывает в y_ значение t[1] + y_ / z_ * (1 - t[2])
231 Записывает в u значение scale * x_
232 Записывает в v значение scale * y_
```

<a id="sym-716938"></a>

## cv::detail::PlaneProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 237 · function

```
void cv::detail::PlaneProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 237–249

```
239 Записывает в u значение u / scale - t[0]
240 Записывает в v значение v / scale - t[1]
242 Объявляет — float z;
243 Записывает в x значение k_rinv[0] * u + k_rinv[1] * v + k_rinv[2] * (1 - t[2])
244 Записывает в y значение k_rinv[3] * u + k_rinv[4] * v + k_rinv[5] * (1 - t[2])
245 Записывает в z значение k_rinv[6] * u + k_rinv[7] * v + k_rinv[8] * (1 - t[2])
247 Обновляет x операцией /= с z
248 Обновляет y операцией /= с z
```

<a id="sym-716939"></a>

## cv::detail::SphericalProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 253 · function

```
void cv::detail::SphericalProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 253–262

```
255 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
256 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
257 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
259 Записывает в u значение scale * atan2f(x_, z_)
260 Объявляет — float w = y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_);
261 Записывает в v значение scale * (static_cast<float>(CV_PI) - acosf(w == w ? w : 0))
```

<a id="sym-716940"></a>

## cv::detail::SphericalProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 266 · function

```
void cv::detail::SphericalProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 266–283

```
268 Обновляет u операцией /= с scale
269 Обновляет v операцией /= с scale
271 Объявляет — float sinv = sinf(static_cast<float>(CV_PI) - v);
272 Объявляет — float x_ = sinv * sinf(u);
273 Объявляет — float y_ = cosf(static_cast<float>(CV_PI) - v);
274 Объявляет — float z_ = sinv * cosf(u);
276 Объявляет — float z;
277 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
278 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
279 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
281 Если (z > 0)
281   Обновляет x операцией /= с z
281   Обновляет y операцией /= с z
282 Иначе
282   Записывает в x значение y = -1
```

<a id="sym-716941"></a>

## cv::detail::CylindricalProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 287 · function

```
void cv::detail::CylindricalProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 287–295

```
289 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
290 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
291 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
293 Записывает в u значение scale * atan2f(x_, z_)
294 Записывает в v значение scale * y_ / sqrtf(x_ * x_ + z_ * z_)
```

<a id="sym-716942"></a>

## cv::detail::CylindricalProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 299 · function

```
void cv::detail::CylindricalProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 299–315

```
301 Обновляет u операцией /= с scale
302 Обновляет v операцией /= с scale
304 Объявляет — float x_ = sinf(u);
305 Объявляет — float y_ = v;
306 Объявляет — float z_ = cosf(u);
308 Объявляет — float z;
309 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
310 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
311 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
313 Если (z > 0)
313   Обновляет x операцией /= с z
313   Обновляет y операцией /= с z
314 Иначе
314   Записывает в x значение y = -1
```

<a id="sym-716943"></a>

## cv::detail::FisheyeProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 318 · function

```
void cv::detail::FisheyeProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 318–329

```
320 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
321 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
322 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
324 Объявляет — float u_ = atan2f(x_, z_);
325 Объявляет — float v_ = (float)CV_PI - acosf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
327 Записывает в u значение scale * v_ * cosf(u_)
328 Записывает в v значение scale * v_ * sinf(u_)
```

<a id="sym-716944"></a>

## cv::detail::FisheyeProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 332 · function

```
void cv::detail::FisheyeProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 332–352

```
334 Обновляет u операцией /= с scale
335 Обновляет v операцией /= с scale
337 Объявляет — float u_ = atan2f(v, u);
338 Объявляет — float v_ = sqrtf(u*u + v*v);
340 Объявляет — float sinv = sinf((float)CV_PI - v_);
341 Объявляет — float x_ = sinv * sinf(u_);
342 Объявляет — float y_ = cosf((float)CV_PI - v_);
343 Объявляет — float z_ = sinv * cosf(u_);
345 Объявляет — float z;
346 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
347 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
348 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
350 Если (z > 0)
350   Обновляет x операцией /= с z
350   Обновляет y операцией /= с z
351 Иначе
351   Записывает в x значение y = -1
```

<a id="sym-716945"></a>

## cv::detail::StereographicProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 355 · function

```
void cv::detail::StereographicProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 355–368

```
357 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
358 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
359 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
361 Объявляет — float u_ = atan2f(x_, z_);
362 Объявляет — float v_ = (float)CV_PI - acosf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
364 Объявляет — float r = sinf(v_) / (1 - cosf(v_));
366 Записывает в u значение scale * r * std::cos(u_)
367 Записывает в v значение scale * r * std::sin(u_)
```

<a id="sym-716946"></a>

## cv::detail::StereographicProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 371 · function

```
void cv::detail::StereographicProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 371–392

```
373 Обновляет u операцией /= с scale
374 Обновляет v операцией /= с scale
376 Объявляет — float u_ = atan2f(v, u);
377 Объявляет — float r = sqrtf(u*u + v*v);
378 Объявляет — float v_ = 2 * atanf(1.f / r);
380 Объявляет — float sinv = sinf((float)CV_PI - v_);
381 Объявляет — float x_ = sinv * sinf(u_);
382 Объявляет — float y_ = cosf((float)CV_PI - v_);
383 Объявляет — float z_ = sinv * cosf(u_);
385 Объявляет — float z;
386 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
387 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
388 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
390 Если (z > 0)
390   Обновляет x операцией /= с z
390   Обновляет y операцией /= с z
391 Иначе
391   Записывает в x значение y = -1
```

<a id="sym-716947"></a>

## cv::detail::CompressedRectilinearProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 395 · function

```
void cv::detail::CompressedRectilinearProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 395–406

```
397 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
398 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
399 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
401 Объявляет — float u_ = atan2f(x_, z_);
402 Объявляет — float v_ = asinf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
404 Записывает в u значение scale * a * tanf(u_ / a)
405 Записывает в v значение scale * b * tanf(v_) / cosf(u_)
```

<a id="sym-716948"></a>

## cv::detail::CompressedRectilinearProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 409 · function

```
void cv::detail::CompressedRectilinearProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 409–430

```
411 Обновляет u операцией /= с scale
412 Обновляет v операцией /= с scale
414 Объявляет — float aatg = a * atanf(u / a);
415 Объявляет — float u_ = aatg;
416 Объявляет — float v_ = atanf(v * cosf(aatg) / b);
418 Объявляет — float cosv = cosf(v_);
419 Объявляет — float x_ = cosv * sinf(u_);
420 Объявляет — float y_ = sinf(v_);
421 Объявляет — float z_ = cosv * cosf(u_);
423 Объявляет — float z;
424 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
425 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
426 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
428 Если (z > 0)
428   Обновляет x операцией /= с z
428   Обновляет y операцией /= с z
429 Иначе
429   Записывает в x значение y = -1
```

<a id="sym-716949"></a>

## cv::detail::CompressedRectilinearPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 433 · function

```
void cv::detail::CompressedRectilinearPortraitProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 433–444

```
435 Объявляет — float y_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
436 Объявляет — float x_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
437 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
439 Объявляет — float u_ = atan2f(x_, z_);
440 Объявляет — float v_ = asinf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
442 Записывает в u значение - scale * a * tanf(u_ / a)
443 Записывает в v значение scale * b * tanf(v_) / cosf(u_)
```

<a id="sym-716950"></a>

## cv::detail::CompressedRectilinearPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 447 · function

```
void cv::detail::CompressedRectilinearPortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 447–468

```
449 Обновляет u операцией /= с - scale
450 Обновляет v операцией /= с scale
452 Объявляет — float aatg = a * atanf(u / a);
453 Объявляет — float u_ = aatg;
454 Объявляет — float v_ = atanf(v * cosf( aatg ) / b);
456 Объявляет — float cosv = cosf(v_);
457 Объявляет — float y_ = cosv * sinf(u_);
458 Объявляет — float x_ = sinf(v_);
459 Объявляет — float z_ = cosv * cosf(u_);
461 Объявляет — float z;
462 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
463 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
464 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
466 Если (z > 0)
466   Обновляет x операцией /= с z
466   Обновляет y операцией /= с z
467 Иначе
467   Записывает в x значение y = -1
```

<a id="sym-716951"></a>

## cv::detail::PaniniProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 471 · function

```
void cv::detail::PaniniProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 471–488

```
473 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
474 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
475 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
477 Объявляет — float u_ = atan2f(x_, z_);
478 Объявляет — float v_ = asinf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
480 Объявляет — float tg = a * tanf(u_ / a);
481 Записывает в u значение scale * tg
483 Объявляет — float sinu = sinf(u_);
484 Если ( fabs(sinu) < 1E-7 )
485   Записывает в v значение scale * b * tanf(v_)
486 Иначе
487   Записывает в v значение scale * b * tg * tanf(v_) / sinu
```

<a id="sym-716952"></a>

## cv::detail::PaniniProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 491 · function

```
void cv::detail::PaniniProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 491–517

```
493 Обновляет u операцией /= с scale
494 Обновляет v операцией /= с scale
496 Объявляет — float lamda = a * atanf(u / a);
497 Объявляет — float u_ = lamda;
499 Объявляет — float v_;
500 Если ( fabs(lamda) > 1E-7)
501   Записывает в v_ значение atanf(v * sinf(lamda) / (b * a * tanf(lamda / a)))
502 Иначе
503   Записывает в v_ значение atanf(v / b)
505 Объявляет — float cosv = cosf(v_);
506 Объявляет — float x_ = cosv * sinf(u_);
507 Объявляет — float y_ = sinf(v_);
508 Объявляет — float z_ = cosv * cosf(u_);
510 Объявляет — float z;
511 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
512 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
513 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
515 Если (z > 0)
515   Обновляет x операцией /= с z
515   Обновляет y операцией /= с z
516 Иначе
516   Записывает в x значение y = -1
```

<a id="sym-716953"></a>

## cv::detail::PaniniPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 520 · function

```
void cv::detail::PaniniPortraitProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 520–537

```
522 Объявляет — float y_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
523 Объявляет — float x_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
524 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
526 Объявляет — float u_ = atan2f(x_, z_);
527 Объявляет — float v_ = asinf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
529 Объявляет — float tg = a * tanf(u_ / a);
530 Записывает в u значение - scale * tg
532 Объявляет — float sinu = sinf( u_ );
533 Если ( fabs(sinu) < 1E-7 )
534   Записывает в v значение scale * b * tanf(v_)
535 Иначе
536   Записывает в v значение scale * b * tg * tanf(v_) / sinu
```

<a id="sym-716954"></a>

## cv::detail::PaniniPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 540 · function

```
void cv::detail::PaniniPortraitProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 540–566

```
542 Обновляет u операцией /= с - scale
543 Обновляет v операцией /= с scale
545 Объявляет — float lamda = a * atanf(u / a);
546 Объявляет — float u_ = lamda;
548 Объявляет — float v_;
549 Если ( fabs(lamda) > 1E-7)
550   Записывает в v_ значение atanf(v * sinf(lamda) / (b * a * tanf(lamda/a)))
551 Иначе
552   Записывает в v_ значение atanf(v / b)
554 Объявляет — float cosv = cosf(v_);
555 Объявляет — float y_ = cosv * sinf(u_);
556 Объявляет — float x_ = sinf(v_);
557 Объявляет — float z_ = cosv * cosf(u_);
559 Объявляет — float z;
560 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
561 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
562 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
564 Если (z > 0)
564   Обновляет x операцией /= с z
564   Обновляет y операцией /= с z
565 Иначе
565   Записывает в x значение y = -1
```

<a id="sym-716955"></a>

## cv::detail::MercatorProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 569 · function

```
void cv::detail::MercatorProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 569–580

```
571 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
572 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
573 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
575 Объявляет — float u_ = atan2f(x_, z_);
576 Объявляет — float v_ = asinf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
578 Записывает в u значение scale * u_
579 Записывает в v значение scale * logf( tanf( (float)(CV_PI/4) + v_/2 ) )
```

<a id="sym-716956"></a>

## cv::detail::MercatorProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 583 · function

```
void cv::detail::MercatorProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 583–603

```
585 Обновляет u операцией /= с scale
586 Обновляет v операцией /= с scale
588 Объявляет — float v_ = atanf( sinhf(v) );
589 Объявляет — float u_ = u;
591 Объявляет — float cosv = cosf(v_);
592 Объявляет — float x_ = cosv * sinf(u_);
593 Объявляет — float y_ = sinf(v_);
594 Объявляет — float z_ = cosv * cosf(u_);
596 Объявляет — float z;
597 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
598 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
599 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
601 Если (z > 0)
601   Обновляет x операцией /= с z
601   Обновляет y операцией /= с z
602 Иначе
602   Записывает в x значение y = -1
```

<a id="sym-716957"></a>

## cv::detail::TransverseMercatorProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 606 · function

```
void cv::detail::TransverseMercatorProjector::mapForward(float x,float y,float & u,float & v)
```

AST · строки 606–619

```
608 Объявляет — float x_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
609 Объявляет — float y_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
610 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
612 Объявляет — float u_ = atan2f(x_, z_);
613 Объявляет — float v_ = asinf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_));
615 Объявляет — float B = cosf(v_) * sinf(u_);
617 Записывает в u значение scale / 2 * logf( (1+B) / (1-B) )
618 Записывает в v значение scale * atan2f(tanf(v_), cosf(u_))
```

<a id="sym-716958"></a>

## cv::detail::TransverseMercatorProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 622 · function

```
void cv::detail::TransverseMercatorProjector::mapBackward(float u,float v,float & x,float & y)
```

AST · строки 622–642

```
624 Обновляет u операцией /= с scale
625 Обновляет v операцией /= с scale
627 Объявляет — float v_ = asinf( sinf(v) / coshf(u) );
628 Объявляет — float u_ = atan2f( sinhf(u), std::cos(v) );
630 Объявляет — float cosv = cosf(v_);
631 Объявляет — float x_ = cosv * sinf(u_);
632 Объявляет — float y_ = sinf(v_);
633 Объявляет — float z_ = cosv * cosf(u_);
635 Объявляет — float z;
636 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
637 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
638 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
640 Если (z > 0)
640   Обновляет x операцией /= с z
640   Обновляет y операцией /= с z
641 Иначе
641   Записывает в x значение y = -1
```

<a id="sym-716959"></a>

## cv::detail::SphericalPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 645 · function

```
void cv::detail::SphericalPortraitProjector::mapForward(float x,float y,float & u0,float & v0)
```

AST · строки 645–660

```
647 Объявляет — float x0_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
648 Объявляет — float y0_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
649 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
651 Объявляет — float x_ = y0_;
652 Объявляет — float y_ = x0_;
653 Объявляет — float u, v;
655 Записывает в u значение scale * atan2f(x_, z_)
656 Записывает в v значение scale * (static_cast<float>(CV_PI) - acosf(y_ / sqrtf(x_ * x_ + y_ * y_ + z_ * z_)))
658 Записывает в u0 значение -u
659 Записывает в v0 значение v
```

<a id="sym-716960"></a>

## cv::detail::SphericalPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 664 · function

```
void cv::detail::SphericalPortraitProjector::mapBackward(float u0,float v0,float & x,float & y)
```

AST · строки 664–688

```
666 Объявляет — float u, v;
667 Записывает в u значение -u0
668 Записывает в v значение v0
670 Обновляет u операцией /= с scale
671 Обновляет v операцией /= с scale
673 Объявляет — float sinv = sinf(static_cast<float>(CV_PI) - v);
674 Объявляет — float x0_ = sinv * sinf(u);
675 Объявляет — float y0_ = cosf(static_cast<float>(CV_PI) - v);
676 Объявляет — float z_ = sinv * cosf(u);
678 Объявляет — float x_ = y0_;
679 Объявляет — float y_ = x0_;
681 Объявляет — float z;
682 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
683 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
684 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
686 Если (z > 0)
686   Обновляет x операцией /= с z
686   Обновляет y операцией /= с z
687 Иначе
687   Записывает в x значение y = -1
```

<a id="sym-716961"></a>

## cv::detail::CylindricalPortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 691 · function

```
void cv::detail::CylindricalPortraitProjector::mapForward(float x,float y,float & u0,float & v0)
```

AST · строки 691–706

```
693 Объявляет — float x0_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
694 Объявляет — float y0_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
695 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
697 Объявляет — float x_ = y0_;
698 Объявляет — float y_ = x0_;
699 Объявляет — float u, v;
701 Записывает в u значение scale * atan2f(x_, z_)
702 Записывает в v значение scale * y_ / sqrtf(x_ * x_ + z_ * z_)
704 Записывает в u0 значение -u
705 Записывает в v0 значение v
```

<a id="sym-716962"></a>

## cv::detail::CylindricalPortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 710 · function

```
void cv::detail::CylindricalPortraitProjector::mapBackward(float u0,float v0,float & x,float & y)
```

AST · строки 710–733

```
712 Объявляет — float u, v;
713 Записывает в u значение -u0
714 Записывает в v значение v0
716 Обновляет u операцией /= с scale
717 Обновляет v операцией /= с scale
719 Объявляет — float x0_ = sinf(u);
720 Объявляет — float y0_ = v;
721 Объявляет — float z_ = cosf(u);
723 Объявляет — float x_ = y0_;
724 Объявляет — float y_ = x0_;
726 Объявляет — float z;
727 Записывает в x значение k_rinv[0] * x_ + k_rinv[1] * y_ + k_rinv[2] * z_
728 Записывает в y значение k_rinv[3] * x_ + k_rinv[4] * y_ + k_rinv[5] * z_
729 Записывает в z значение k_rinv[6] * x_ + k_rinv[7] * y_ + k_rinv[8] * z_
731 Если (z > 0)
731   Обновляет x операцией /= с z
731   Обновляет y операцией /= с z
732 Иначе
732   Записывает в x значение y = -1
```

<a id="sym-716963"></a>

## cv::detail::PlanePortraitProjector::mapForward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 736 · function

```
void cv::detail::PlanePortraitProjector::mapForward(float x,float y,float & u0,float & v0)
```

AST · строки 736–754

```
738 Объявляет — float x0_ = r_kinv[0] * x + r_kinv[1] * y + r_kinv[2];
739 Объявляет — float y0_ = r_kinv[3] * x + r_kinv[4] * y + r_kinv[5];
740 Объявляет — float z_ = r_kinv[6] * x + r_kinv[7] * y + r_kinv[8];
742 Объявляет — float x_ = y0_;
743 Объявляет — float y_ = x0_;
745 Записывает в x_ значение t[0] + x_ / z_ * (1 - t[2])
746 Записывает в y_ значение t[1] + y_ / z_ * (1 - t[2])
748 Объявляет — float u,v;
749 Записывает в u значение scale * x_
750 Записывает в v значение scale * y_
752 Записывает в u0 значение -u
753 Записывает в v0 значение v
```

<a id="sym-716964"></a>

## cv::detail::PlanePortraitProjector::mapBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/detail/warpers_inl.hpp, строка 758 · function

```
void cv::detail::PlanePortraitProjector::mapBackward(float u0,float v0,float & x,float & y)
```

AST · строки 758–774

```
760 Объявляет — float u, v;
761 Записывает в u значение -u0
762 Записывает в v значение v0
764 Записывает в u значение u / scale - t[0]
765 Записывает в v значение v / scale - t[1]
767 Объявляет — float z;
768 Записывает в x значение k_rinv[0] * v + k_rinv[1] * u + k_rinv[2] * (1 - t[2])
769 Записывает в y значение k_rinv[3] * v + k_rinv[4] * u + k_rinv[5] * (1 - t[2])
770 Записывает в z значение k_rinv[6] * v + k_rinv[7] * u + k_rinv[8] * (1 - t[2])
772 Обновляет x операцией /= с z
773 Обновляет y операцией /= с z
```

<a id="sym-716965"></a>

## cv::PyRotationWarper::PyRotationWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 55 · prototype

```
CV_WRAP cv::PyRotationWarper::PyRotationWarper(String type,float scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-716966"></a>

## cv::PyRotationWarper::PyRotationWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 56 · function

```
CV_WRAP cv::PyRotationWarper::PyRotationWarper()
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-716967"></a>

## cv::PyRotationWarper::~PyRotationWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 57 · function

```
cv::PyRotationWarper::~PyRotationWarper()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-716968"></a>

## cv::PyRotationWarper::warpPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 66 · prototype

```
CV_WRAP Point2f cv::PyRotationWarper::warpPoint(const Point2f & pt,InputArray K,InputArray R)
```

Комментарий исходника

```
@brief Projects the image point.

@param pt Source point
@param K Camera intrinsic parameters
@param R Camera rotation matrix
@return Projected point
```

<a id="sym-716969"></a>

## cv::PyRotationWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 76 · function

```
CV_WRAP Point2f cv::PyRotationWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

AST · строки 76–80

```
78 Вызывает CV_UNUSED(pt)
78 Вызывает CV_UNUSED(K)
78 Вызывает CV_UNUSED(R)
79 Вызывает CV_Error(Error::StsNotImplemented, "")
```

<a id="sym-716970"></a>

## cv::PyRotationWarper::warpPointBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 82 · prototype

```
CV_WRAP Point2f cv::PyRotationWarper::warpPointBackward(const Point2f & pt,InputArray K,InputArray R)
```

[Разбор связанной реализации](symbols-0717.md#sym-716969)

<a id="sym-716971"></a>

## cv::PyRotationWarper::buildMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 93 · prototype

```
CV_WRAP Rect cv::PyRotationWarper::buildMaps(Size src_size,InputArray K,InputArray R,OutputArray xmap,OutputArray ymap)
```

Комментарий исходника

```
@brief Builds the projection maps according to the given camera data.

@param src_size Source image size
@param K Camera intrinsic parameters
@param R Camera rotation matrix
@param xmap Projection map for the x axis
@param ymap Projection map for the y axis
@return Projected image minimum bounding box
```

<a id="sym-716972"></a>

## cv::PyRotationWarper::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 105 · prototype

```
CV_WRAP Point cv::PyRotationWarper::warp(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,CV_OUT OutputArray dst)
```

Комментарий исходника

```
@brief Projects the image.

@param src Source image
@param K Camera intrinsic parameters
@param R Camera rotation matrix
@param interp_mode Interpolation mode
@param border_mode Border extrapolation mode
@param dst Projected image
@return Project image top-left corner
```

<a id="sym-716973"></a>

## cv::PyRotationWarper::warpBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 118 · prototype

```
CV_WRAP void cv::PyRotationWarper::warpBackward(InputArray src,InputArray K,InputArray R,int interp_mode,int border_mode,Size dst_size,CV_OUT OutputArray dst)
```

Комментарий исходника

```
@brief Projects the image backward.

@param src Projected image
@param K Camera intrinsic parameters
@param R Camera rotation matrix
@param interp_mode Interpolation mode
@param border_mode Border extrapolation mode
@param dst_size Backward-projected image size
@param dst Backward-projected image
```

<a id="sym-716974"></a>

## cv::PyRotationWarper::warpRoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 127 · prototype

```
CV_WRAP Rect cv::PyRotationWarper::warpRoi(Size src_size,InputArray K,InputArray R)
```

Комментарий исходника

```
@param src_size Source image bounding box
@param K Camera intrinsic parameters
@param R Camera rotation matrix
@return Projected image minimum bounding box
```

<a id="sym-716975"></a>

## cv::PyRotationWarper::getScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 129 · function

```
CV_WRAP float cv::PyRotationWarper::getScale() const
```

AST · строки 129–129

```
129 Возвращает 1.f
```

<a id="sym-716976"></a>

## cv::PyRotationWarper::setScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 130 · function

```
CV_WRAP void cv::PyRotationWarper::setScale(float)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-716977"></a>

## cv::WarperCreator::~WarperCreator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 142 · function

```
CV_WRAP cv::WarperCreator::~WarperCreator()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-716978"></a>

## cv::WarperCreator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 143 · prototype

```
Ptr<detail::RotationWarper> cv::WarperCreator::create(float scale) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-716979"></a>

## cv::PlaneWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 153 · function

```
Ptr<detail::RotationWarper> cv::PlaneWarper::create(float scale) const
```

AST · строки 153–153

```
153 Возвращает makePtr<detail::PlaneWarper>(scale)
```

<a id="sym-716980"></a>

## cv::AffineWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 162 · function

```
Ptr<detail::RotationWarper> cv::AffineWarper::create(float scale) const
```

AST · строки 162–162

```
162 Возвращает makePtr<detail::AffineWarper>(scale)
```

<a id="sym-716981"></a>

## cv::CylindricalWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 171 · function

```
Ptr<detail::RotationWarper> cv::CylindricalWarper::create(float scale) const
```

AST · строки 171–171

```
171 Возвращает makePtr<detail::CylindricalWarper>(scale)
```

<a id="sym-716982"></a>

## cv::SphericalWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 178 · function

```
Ptr<detail::RotationWarper> cv::SphericalWarper::create(float scale) const
```

AST · строки 178–178

```
178 Возвращает makePtr<detail::SphericalWarper>(scale)
```

<a id="sym-716983"></a>

## cv::FisheyeWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 184 · function

```
Ptr<detail::RotationWarper> cv::FisheyeWarper::create(float scale) const
```

AST · строки 184–184

```
184 Возвращает makePtr<detail::FisheyeWarper>(scale)
```

<a id="sym-716984"></a>

## cv::StereographicWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 190 · function

```
Ptr<detail::RotationWarper> cv::StereographicWarper::create(float scale) const
```

AST · строки 190–190

```
190 Возвращает makePtr<detail::StereographicWarper>(scale)
```

<a id="sym-716985"></a>

## cv::CompressedRectilinearWarper::CompressedRectilinearWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 197 · function

```
cv::CompressedRectilinearWarper::CompressedRectilinearWarper(float A=1,float B=1)
```

AST · строки 197–200

```
199 Записывает в a значение A
199 Записывает в b значение B
```

<a id="sym-716986"></a>

## cv::CompressedRectilinearWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 201 · function

```
Ptr<detail::RotationWarper> cv::CompressedRectilinearWarper::create(float scale) const
```

AST · строки 201–201

```
201 Возвращает makePtr<detail::CompressedRectilinearWarper>(scale, a, b)
```

<a id="sym-716987"></a>

## cv::CompressedRectilinearPortraitWarper::CompressedRectilinearPortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 208 · function

```
cv::CompressedRectilinearPortraitWarper::CompressedRectilinearPortraitWarper(float A=1,float B=1)
```

AST · строки 208–211

```
210 Записывает в a значение A
210 Записывает в b значение B
```

<a id="sym-716988"></a>

## cv::CompressedRectilinearPortraitWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 212 · function

```
Ptr<detail::RotationWarper> cv::CompressedRectilinearPortraitWarper::create(float scale) const
```

AST · строки 212–212

```
212 Возвращает makePtr<detail::CompressedRectilinearPortraitWarper>(scale, a, b)
```

<a id="sym-716989"></a>

## cv::PaniniWarper::PaniniWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 219 · function

```
cv::PaniniWarper::PaniniWarper(float A=1,float B=1)
```

AST · строки 219–222

```
221 Записывает в a значение A
221 Записывает в b значение B
```

<a id="sym-716990"></a>

## cv::PaniniWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 223 · function

```
Ptr<detail::RotationWarper> cv::PaniniWarper::create(float scale) const
```

AST · строки 223–223

```
223 Возвращает makePtr<detail::PaniniWarper>(scale, a, b)
```

<a id="sym-716991"></a>

## cv::PaniniPortraitWarper::PaniniPortraitWarper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 230 · function

```
cv::PaniniPortraitWarper::PaniniPortraitWarper(float A=1,float B=1)
```

AST · строки 230–233

```
232 Записывает в a значение A
232 Записывает в b значение B
```

<a id="sym-716992"></a>

## cv::PaniniPortraitWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 234 · function

```
Ptr<detail::RotationWarper> cv::PaniniPortraitWarper::create(float scale) const
```

AST · строки 234–234

```
234 Возвращает makePtr<detail::PaniniPortraitWarper>(scale, a, b)
```

<a id="sym-716993"></a>

## cv::MercatorWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 240 · function

```
Ptr<detail::RotationWarper> cv::MercatorWarper::create(float scale) const
```

AST · строки 240–240

```
240 Возвращает makePtr<detail::MercatorWarper>(scale)
```

<a id="sym-716994"></a>

## cv::TransverseMercatorWarper::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 246 · function

```
Ptr<detail::RotationWarper> cv::TransverseMercatorWarper::create(float scale) const
```

AST · строки 246–246

```
246 Возвращает makePtr<detail::TransverseMercatorWarper>(scale)
```

<a id="sym-716995"></a>

## cv::PlaneWarperGpu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 255 · function

```
Ptr<detail::RotationWarper> cv::PlaneWarperGpu::create(float scale) const
```

AST · строки 255–255

```
255 Возвращает makePtr<detail::PlaneWarperGpu>(scale)
```

<a id="sym-716996"></a>

## cv::CylindricalWarperGpu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 262 · function

```
Ptr<detail::RotationWarper> cv::CylindricalWarperGpu::create(float scale) const
```

AST · строки 262–262

```
262 Возвращает makePtr<detail::CylindricalWarperGpu>(scale)
```

<a id="sym-716997"></a>

## cv::SphericalWarperGpu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/stitching/warpers.hpp, строка 269 · function

```
Ptr<detail::RotationWarper> cv::SphericalWarperGpu::create(float scale) const
```

AST · строки 269–269

```
269 Возвращает makePtr<detail::SphericalWarperGpu>(scale)
```

<a id="sym-716998"></a>

## cv::structured_light::GrayCodePattern::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 78 · prototype

```
cv::structured_light::GrayCodePattern::Params::Params()
```

Вхождение вызова · строки 78–78

```
78 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-716999"></a>

## cv::structured_light::GrayCodePattern::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 86 · prototype

```
Ptr<GrayCodePattern> cv::structured_light::GrayCodePattern::create(const GrayCodePattern::Params & parameters=GrayCodePattern::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters GrayCodePattern parameters GrayCodePattern::Params: the width and the height of the projector.
```

<a id="sym-717000"></a>

## cv::structured_light::GrayCodePattern::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 90 · prototype

```
CV_WRAP Ptr<GrayCodePattern> cv::structured_light::GrayCodePattern::create(int width,int height)
```

Реализация для этой записи пока не установлена.

