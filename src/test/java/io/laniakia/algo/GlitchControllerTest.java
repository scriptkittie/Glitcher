package io.laniakia.algo;

import static org.junit.jupiter.api.Assertions.*;

import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.nio.file.Path;
import java.util.Collections;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import io.laniakia.util.ImageUtil;
import io.laniakia.util.RecipeIO;

class GlitchControllerTest {
	private BufferedImage run(GlitchAlgorithm algorithm, BufferedImage source) throws Exception {
		GlitchController controller = new GlitchController(Collections.singletonList(algorithm));
		return controller.getGlitchChain(new ByteArrayInputStream(ImageUtil.getImageBytes(source)));
	}

	@Test void preservesTransparentPixelsThroughEmptyChain() throws Exception {
		BufferedImage source = new BufferedImage(2, 1, BufferedImage.TYPE_INT_ARGB);
		source.setRGB(0, 0, 0x00112233);
		source.setRGB(1, 0, 0x80445566);
		BufferedImage result = new GlitchController().getGlitchChain(new ByteArrayInputStream(ImageUtil.getImageBytes(source)));
		assertEquals(source.getRGB(0, 0), result.getRGB(0, 0));
		assertEquals(source.getRGB(1, 0), result.getRGB(1, 0));
	}

	@Test void seededEffectsProduceRepeatableOutput() throws Exception {
		BufferedImage source = new BufferedImage(80, 60, BufferedImage.TYPE_INT_ARGB);
		for (int y = 0; y < source.getHeight(); y++) for (int x = 0; x < source.getWidth(); x++)
			source.setRGB(x, y, 0xff000000 | ((x * 31 & 255) << 16) | ((y * 37 & 255) << 8) | (x + y & 255));
		PixelSlice first = new PixelSlice(); first.setSeed(42);
		first.setPixelGlitchParameters(Collections.<String,Object>singletonMap("distortionAmount", 12));
		PixelSlice second = new PixelSlice(); second.setSeed(42);
		second.setPixelGlitchParameters(Collections.<String,Object>singletonMap("distortionAmount", 12));
		assertArrayEquals(ImageUtil.getImageBytes(run(first, source)), ImageUtil.getImageBytes(run(second, source)));
	}

	@Test void reportsEffectFailuresInsteadOfSilentlySkipping() throws Exception {
		GlitchAlgorithm broken = new GlitchAlgorithm() {
			@Override public byte[] glitchPixels(byte[] input) { throw new IllegalArgumentException("broken effect"); }
		};
		GlitchController controller = new GlitchController(Collections.singletonList(broken));
		BufferedImage source = new BufferedImage(1, 1, BufferedImage.TYPE_INT_ARGB);
		IllegalStateException error = assertThrows(IllegalStateException.class, () ->
			controller.getGlitchChain(new ByteArrayInputStream(ImageUtil.getImageBytes(source))));
		assertTrue(error.getMessage().contains("GlitchAlgorithm") || error.getMessage().contains("iteration"));
		assertInstanceOf(IllegalArgumentException.class, error.getCause());
	}

	@Test void rejectsUnsupportedImageBytes() {
		assertThrows(java.io.IOException.class, () -> new GlitchController().getGlitchChain(new ByteArrayInputStream(new byte[] {1, 2, 3})));
	}

	@Test void recipeRoundTripPreservesEffectOrderSettingsAndSeeds(@TempDir Path directory) throws Exception {
		GlitchController before = new GlitchController();
		PixelSlice slice = (PixelSlice) before.addAlgorithm(io.laniakia.util.GlitchTypes.PIXEL_SLICE,
				Collections.<String, Object>singletonMap("distortionAmount", 7));
		slice.setSeed(123456789L);
		slice.setIterations(3);
		Path file = directory.resolve("test.gkrecipe");
		RecipeIO.save(file, before);
		GlitchController after = RecipeIO.load(file);
		assertEquals(1, after.getAlgorithmList().size());
		GlitchAlgorithm restored = after.getAlgorithmList().get(0);
		assertEquals(io.laniakia.util.GlitchTypes.PIXEL_SLICE, restored.getName());
		assertEquals(123456789L, restored.getSeed());
		assertEquals(3, restored.getIterations());
		assertEquals(7, restored.getPixelGlitchParameters().get("distortionAmount"));
	}
}
