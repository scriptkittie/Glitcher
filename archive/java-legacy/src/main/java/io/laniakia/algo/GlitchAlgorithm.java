package io.laniakia.algo;

import java.util.HashMap;
import java.util.Map;
import java.util.Random;

import io.laniakia.ui.SelectionShape;
import io.laniakia.util.GlitchTypes;

public abstract class GlitchAlgorithm
{
	private int iterations;
	private GlitchTypes name;
	private String description;
	private Map<String, Object> pixelGlitchParameters;
	private SelectionShape selectionPoint;
	private long seed = new Random().nextLong();
	private Random random = new Random(seed);

	public GlitchAlgorithm()
	{
		this.iterations = 1;
		this.pixelGlitchParameters = new HashMap<String, Object>();
	}
	public GlitchAlgorithm(SelectionShape selectionPoint)
	{
		super();
		this.selectionPoint = selectionPoint;
	}

	public abstract byte[] glitchPixels(byte[] inputImageBytes) throws Exception;

	/** Random seed used by this effect. The controller resets the generator at the start of each render. */
	public long getSeed() { return seed; }
	public void setSeed(long seed) { this.seed = seed; resetRandom(); }
	public void resetRandom() { this.random = new Random(seed); }
	protected Random random() { return random; }
	protected int randomInt(int origin, int bound) {
		if (bound <= origin) return origin;
		return origin + random.nextInt(bound - origin);
	}
	protected double randomDouble(double origin, double bound) {
		if (bound <= origin) return origin;
		return origin + random.nextDouble() * (bound - origin);
	}

	public int getIterations()
	{
		return iterations;
	}
	public void setIterations(int iterations)
	{
		this.iterations = iterations;
	}
	public GlitchTypes getName()
	{
		return name;
	}
	public void setName(GlitchTypes name)
	{
		this.name = name;
	}
	public String getDescription()
	{
		return description;
	}
	public void setDescription(String description)
	{
		this.description = description;
	}
	public Map<String, Object> getPixelGlitchParameters() {
		return pixelGlitchParameters;
	}

	public void setPixelGlitchParameters(Map<String, Object> pixelGlitchParameters) {
		this.pixelGlitchParameters = pixelGlitchParameters == null
				? new HashMap<String, Object>() : new HashMap<String, Object>(pixelGlitchParameters);
	}

	public SelectionShape getSelectionPoint()
	{
		return selectionPoint;
	}
	public void setSelectionPoint(SelectionShape selectionPoint)
	{
		this.selectionPoint = selectionPoint;
	}

	@Override
	public String toString()
	{
		return this.name == null ? getClass().getSimpleName() : this.name.toString();
	}
}
