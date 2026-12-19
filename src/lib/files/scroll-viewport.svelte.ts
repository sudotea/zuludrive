export class ScrollViewport {
	element = $state<HTMLElement | null>(null);
	scrollTop = $state(0);
	height = $state(0);
	width = $state(0);

	attach(element: HTMLElement): () => void {
		this.element = element;
		const update = () => {
			this.scrollTop = element.scrollTop;
			this.height = element.clientHeight;
			this.width = element.clientWidth;
		};
		update();
		const resizeObserver = new ResizeObserver(update);
		resizeObserver.observe(element);
		const handleScroll = () => {
			this.scrollTop = element.scrollTop;
		};
		element.addEventListener('scroll', handleScroll, { passive: true });
		return () => {
			resizeObserver.disconnect();
			element.removeEventListener('scroll', handleScroll);
			this.element = null;
		};
	}
}
