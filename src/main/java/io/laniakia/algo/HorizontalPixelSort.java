package io.laniakia.algo;

import java.awt.image.BufferedImage;
import java.util.Arrays;

import io.laniakia.util.GlitchTypes;
import io.laniakia.util.ImageUtil;

public class HorizontalPixelSort extends GlitchAlgorithm
{
	public HorizontalPixelSort()
	{
		setName(GlitchTypes.HORIZONTAL_PIXEL_SORT);
		setDescription("Horizontal pixel displacement.");
	}

	@Override
	public byte[] glitchPixels(byte[] inputImageBytes) throws Exception
	{
		int interval = ((Integer) getPixelGlitchParameters().get("interval")).intValue();
		BufferedImage inputImage = ImageUtil.getImageFromBytes(inputImageBytes);
		int[] bufferedImageOutputRGBArray = ImageUtil.getCanvasFormatPixels(inputImage);

		for (int i = 0, j = randomInt(1, Math.max(2, interval)); i < j; i++)
		{
			int pixelEndOffset = random().nextInt(inputImage.getWidth() * inputImage.getHeight() * 4);
			int pixelStartOffset = Math.max(0, pixelEndOffset - (int) (random().nextDouble() * 1000 + 5100));
			if (pixelEndOffset <= pixelStartOffset) continue;
			int[] pixelSubArray = Arrays.copyOfRange(bufferedImageOutputRGBArray, pixelStartOffset, pixelEndOffset);
			int maxOffset = Math.max(1, (inputImage.getWidth() * inputImage.getHeight() * 4) - pixelSubArray.length + 1);
			System.arraycopy(pixelSubArray, 0, bufferedImageOutputRGBArray, random().nextInt(maxOffset), pixelSubArray.length);
		}
		return ImageUtil.getImageBytes(ImageUtil.getImageFromCanvasPixelArray(bufferedImageOutputRGBArray, inputImage));
	}
}
